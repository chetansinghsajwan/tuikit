//! Refs, commits, stashes and per-commit changes (read-only), for pickers and
//! the git panel.

use crate::status::Kind;
use crate::{Error, err};
use gix::bstr::ByteSlice;
use gix::diff::blob::{Algorithm, Diff, InternedInput};
use gix::object::tree::diff::ChangeDetached as Change;

/// Which family a ref belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    Branch,
    Remote,
    Tag,
}

/// A branch, remote branch or tag with the commit it points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefInfo {
    /// Short name: `main`, `origin/main`, `v1.0`.
    pub name: String,
    pub kind: RefKind,

    /// Commit the ref points at (tags are peeled).
    pub oid: String,

    /// The checked-out branch.
    pub is_head: bool,
    pub subject: String,

    /// Commit time, seconds since the epoch.
    pub time: i64,
}

/// The facts about one commit that lists and panels show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitInfo {
    pub oid: String,
    pub short: String,
    pub subject: String,

    /// Full message, without the trailing newline.
    pub message: String,
    pub author: String,
    pub email: String,
    pub time: i64,
    pub parents: Vec<String>,
}

/// One stash entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashInfo {
    /// `stash@{index}`, 0 is the newest.
    pub index: usize,
    pub oid: String,
    pub message: String,
    pub time: i64,
}

/// One file changed by a commit, against its first parent (or the empty tree).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub kind: Kind,
    pub added: u32,
    pub removed: u32,
    pub binary: bool,
}

/// Read the facts of a `gix` commit into a plain `CommitInfo`.
pub(crate) fn commit_info(commit: &gix::Commit<'_>) -> Result<CommitInfo, Error> {
    let msg = commit.message_raw_sloppy().to_str_lossy().trim_end().to_string();
    let author = commit.author().map_err(err)?;
    let oid = commit.id.to_string();
    Ok(CommitInfo {
        short: oid[..oid.len().min(8)].to_string(),
        subject: msg.lines().next().unwrap_or("").to_string(),
        message: msg,
        author: author.name.to_str_lossy().into_owned(),
        email: author.email.to_str_lossy().into_owned(),
        time: author.time().map(|t| t.seconds).unwrap_or(0),
        parents: commit.parent_ids().map(|p| p.to_string()).collect(),
        oid,
    })
}

/// Branches, remotes and tags, checked-out branch first, then by kind and newest first.
pub(crate) fn refs(repo: &gix::Repository) -> Result<Vec<RefInfo>, Error> {
    use gix::reference::Category;
    let head = repo.head_name().ok().flatten().map(|n| n.as_bstr().to_string());
    let mut out = Vec::new();
    let platform = repo.references().map_err(err)?;
    for r in platform.all().map_err(err)? {
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                log::warn!("a ref could not be read and is left out: {e}");
                continue;
            }
        };
        let (kind, short) = match r.name().category_and_short_name() {
            Some((Category::LocalBranch, s)) => (RefKind::Branch, s.to_str_lossy().into_owned()),
            Some((Category::RemoteBranch, s)) => (RefKind::Remote, s.to_str_lossy().into_owned()),
            Some((Category::Tag, s)) => (RefKind::Tag, s.to_str_lossy().into_owned()),
            _ => continue,
        };
        if kind == RefKind::Remote && short.ends_with("/HEAD") {
            continue;
        }
        let mut r = r;
        let id = match r.peel_to_id() {
            Ok(id) => id,
            Err(e) => {
                log::warn!("the ref {short} cannot be resolved and is left out: {e}");
                continue;
            }
        };
        // A tag can point at something that is not a commit; it has no row.
        let commit = match repo.find_commit(id) {
            Ok(commit) => commit,
            Err(e) => {
                log::debug!("the ref {short} does not point at a commit and is left out: {e}");
                continue;
            }
        };
        let info = commit_info(&commit)?;
        out.push(RefInfo {
            is_head: head.as_deref() == Some(r.name().as_bstr().to_str_lossy().as_ref()),
            name: short,
            kind,
            oid: info.oid,
            subject: info.subject,
            time: info.time,
        });
    }
    // Checked-out branch first, then local branches, remotes, tags; newest first within each.
    out.sort_by(|a, b| {
        let rank = |r: &RefInfo| (!r.is_head, r.kind as u8);
        rank(a).cmp(&rank(b)).then(b.time.cmp(&a.time)).then(a.name.cmp(&b.name))
    });
    Ok(out)
}

/// Up to `limit` commits reachable from `HEAD`, newest first.
pub(crate) fn commits(repo: &gix::Repository, limit: usize) -> Result<Vec<CommitInfo>, Error> {
    let Ok(head) = repo.head_commit() else { return Ok(Vec::new()) };
    let walk = head.ancestors().all().map_err(err)?;
    let mut out = Vec::new();
    for info in walk.take(limit) {
        let info = info.map_err(err)?;
        let commit = info.object().map_err(err)?;
        out.push(commit_info(&commit)?);
    }
    Ok(out)
}

/// Up to `limit` commits reachable from any branch, remote or tag (and `HEAD`),
/// in topological order.
pub(crate) fn commits_all(repo: &gix::Repository, limit: usize) -> Result<Vec<CommitInfo>, Error> {
    use gix::revision::walk::Sorting;
    use gix::traverse::commit::simple::CommitTimeOrder;

    let mut tips: Vec<gix::ObjectId> = Vec::new();
    if let Ok(head) = repo.head_commit() {
        tips.push(head.id);
    }

    for r in repo.references().map_err(err)?.all().map_err(err)?.flatten() {
        let mut r = r;
        if r.name().category().is_some_and(|c| {
            matches!(
                c,
                gix::reference::Category::LocalBranch
                    | gix::reference::Category::RemoteBranch
                    | gix::reference::Category::Tag
            )
        }) && let Ok(id) = r.peel_to_id()
            && repo.find_commit(id.detach()).is_ok()
        {
            tips.push(id.detach());
        }
    }

    tips.sort();
    tips.dedup();
    if tips.is_empty() {
        return Ok(Vec::new());
    }

    let walk = repo
        .rev_walk(tips)
        .sorting(Sorting::ByCommitTime(CommitTimeOrder::NewestFirst))
        .all()
        .map_err(err)?;

    let mut out = Vec::new();
    for info in walk.take(limit) {
        let info = info.map_err(err)?;
        out.push(commit_info(&info.object().map_err(err)?)?);
    }

    // Several tips: time order alone can put a parent before its child.
    Ok(crate::graph::topo_order(out))
}

/// Up to `limit` commits reachable from `rev`, newest first.
pub(crate) fn commits_from(
    repo: &gix::Repository,
    rev: &str,
    limit: usize,
) -> Result<Vec<CommitInfo>, Error> {
    let id = repo.rev_parse_single(rev).map_err(err)?;
    let start = repo.find_commit(id).map_err(err)?;
    let walk = start.ancestors().all().map_err(err)?;
    let mut out = Vec::new();
    for info in walk.take(limit) {
        let info = info.map_err(err)?;
        out.push(commit_info(&info.object().map_err(err)?)?);
    }
    Ok(out)
}

/// The stash entries read from the `refs/stash` reflog, newest first.
pub(crate) fn stashes(repo: &gix::Repository) -> Result<Vec<StashInfo>, Error> {
    let Some(stash) = repo.try_find_reference("refs/stash").map_err(err)? else {
        return Ok(Vec::new());
    };
    let mut log = stash.log_iter();
    let Some(iter) = log.rev().map_err(err)? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for (index, line) in iter.flatten().enumerate() {
        out.push(StashInfo {
            index,
            oid: line.new_oid.to_string(),
            message: line.message.to_str_lossy().into_owned(),
            time: line.signature.time.seconds,
        });
    }
    Ok(out)
}

/// One commit by hash, ref name or any rev-spec.
pub(crate) fn commit(repo: &gix::Repository, rev: &str) -> Result<CommitInfo, Error> {
    let id = repo.rev_parse_single(rev).map_err(err)?;
    commit_info(&repo.find_commit(id).map_err(err)?)
}

/// How many lines were added and removed going from `before` to `after`.
fn line_counts(before: &[u8], after: &[u8]) -> (u32, u32) {
    let input = InternedInput::new(before, after);
    let diff = Diff::compute(Algorithm::Histogram, &input);
    diff.hunks().fold((0, 0), |(a, r), h| (a + h.after.len() as u32, r + h.before.len() as u32))
}

/// The bytes of a blob, or nothing if it cannot be read, so one bad object does not fail a listing.
fn blob(repo: &gix::Repository, id: gix::ObjectId) -> Vec<u8> {
    repo.find_blob(id).map(|b| b.detach().data).unwrap_or_default()
}

/// A changed file's contents on both sides of a commit.
struct Side {
    path: String,

    /// Where a renamed file came from.
    old_path: Option<String>,

    /// The file mode before and after, when they differ (`100644` to `100755`).
    modes: Option<(String, String)>,
    kind: Kind,
    before: Vec<u8>,
    after: Vec<u8>,
}

/// The changes of `rev` against its first parent, or against `base` when one is given.
fn sides(repo: &gix::Repository, base: Option<&str>, rev: &str) -> Result<Vec<Side>, Error> {
    let id = repo.rev_parse_single(rev).map_err(err)?;
    let commit = repo.find_commit(id).map_err(err)?;
    let new_tree = commit.tree().map_err(err)?;
    let parent_tree = match base {
        Some(b) => {
            let id = repo.rev_parse_single(b).map_err(err)?;
            Some(repo.find_commit(id).map_err(err)?.tree().map_err(err)?)
        }
        None => match commit.parent_ids().next() {
            Some(p) => Some(repo.find_commit(p).map_err(err)?.tree().map_err(err)?),
            None => None,
        },
    };
    let list = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&new_tree), None).map_err(err)?;

    let mut out = Vec::new();
    for change in list {
        let mode = |m: gix::object::tree::EntryMode| format!("{:o}", m.value());
        let (path, old_path, modes, kind, before, after) = match change {
            Change::Addition { location, id, entry_mode, .. } if entry_mode.is_blob() => (
                location.to_str_lossy().into_owned(),
                None,
                None,
                Kind::Added,
                Vec::new(),
                blob(repo, id),
            ),
            Change::Deletion { location, id, entry_mode, .. } if entry_mode.is_blob() => (
                location.to_str_lossy().into_owned(),
                None,
                None,
                Kind::Deleted,
                blob(repo, id),
                Vec::new(),
            ),
            Change::Modification {
                location,
                previous_id,
                id,
                entry_mode,
                previous_entry_mode,
                ..
            } if entry_mode.is_blob() => {
                let modes = (previous_entry_mode != entry_mode)
                    .then(|| (mode(previous_entry_mode), mode(entry_mode)));
                (
                    location.to_str_lossy().into_owned(),
                    None,
                    modes,
                    Kind::Modified,
                    blob(repo, previous_id),
                    blob(repo, id),
                )
            }
            Change::Rewrite {
                location,
                source_location,
                source_id,
                id,
                entry_mode,
                source_entry_mode,
                ..
            } => {
                let modes = (source_entry_mode != entry_mode)
                    .then(|| (mode(source_entry_mode), mode(entry_mode)));
                (
                    location.to_str_lossy().into_owned(),
                    Some(source_location.to_str_lossy().into_owned()),
                    modes,
                    Kind::Renamed,
                    blob(repo, source_id),
                    blob(repo, id),
                )
            }
            _ => continue, // trees, submodules
        };
        out.push(Side { path, old_path, modes, kind, before, after });
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// The files `rev` changed against `base` (or its first parent), with line counts.
pub(crate) fn changes(
    repo: &gix::Repository,
    base: Option<&str>,
    rev: &str,
) -> Result<Vec<FileChange>, Error> {
    Ok(sides(repo, base, rev)?
        .into_iter()
        .map(|s| {
            let binary = s.before.contains(&0) || s.after.contains(&0);
            let (added, removed) = if binary { (0, 0) } else { line_counts(&s.before, &s.after) };
            FileChange { path: s.path, kind: s.kind, added, removed, binary }
        })
        .collect())
}

/// Whether a patch line is unchanged context, added or removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchKind {
    Context,
    Added,
    Removed,
}

/// One line of a hunk with its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchLine {
    pub kind: PatchKind,
    pub text: String,
}

/// One `@@ -old_start,old_len +new_start,new_len @@` block. A start of 0 means
/// that side is empty (new or deleted file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: u32,
    pub old_len: u32,
    pub new_start: u32,
    pub new_len: u32,
    pub lines: Vec<PatchLine>,
}

/// The patch of one file: its hunks plus the whole text on both sides for highlighting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePatch {
    pub path: String,

    /// Where a renamed file came from.
    pub old_path: Option<String>,

    /// The file mode before and after, when they differ.
    pub modes: Option<(String, String)>,
    pub kind: Kind,
    pub binary: bool,
    pub hunks: Vec<Hunk>,

    /// The whole file before and after (empty for binary files and for files over `FULL_TEXT_MAX`), for
    /// highlighting the hunks in context.
    pub before: String,
    pub after: String,
}

/// Largest file kept whole in a `FilePatch` (bytes).
const FULL_TEXT_MAX: usize = 1 << 20;

/// The text of one side, or nothing when it is binary or too big to keep.
pub(crate) fn full_text(bytes: &[u8]) -> String {
    if bytes.len() > FULL_TEXT_MAX || bytes.contains(&0) {
        return String::new();
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Lines of context around each change.
const CONTEXT: usize = 3;

/// Split bytes into lines (lossy UTF-8) the way the diff counts them.
fn split_lines(b: &[u8]) -> Vec<String> {
    b.lines().map(|l| l.to_str_lossy().into_owned()).collect()
}

/// Diff two versions and group the changes into hunks with `CONTEXT` lines around them, merging
/// changes whose context overlaps.
pub(crate) fn hunks(before: &[u8], after: &[u8]) -> Vec<Hunk> {
    let (old, new) = (split_lines(before), split_lines(after));
    let input = InternedInput::new(before, after);
    let diff = Diff::compute(Algorithm::Histogram, &input);
    let raw: Vec<_> = diff.hunks().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        // Merge changes whose context would touch or overlap.
        let mut j = i;
        while j + 1 < raw.len()
            && (raw[j + 1].before.start as usize).saturating_sub(raw[j].before.end as usize)
                <= 2 * CONTEXT
        {
            j += 1;
        }
        let first = &raw[i];
        let last = &raw[j];
        let lead = CONTEXT.min(first.before.start as usize);
        let old_from = first.before.start as usize - lead;
        let new_from = first.after.start as usize - lead;
        let old_to = (last.before.end as usize + CONTEXT).min(old.len());

        let mut lines = Vec::new();
        let ctx = |lines: &mut Vec<PatchLine>, from: usize, to: usize| {
            for l in &old[from..to] {
                lines.push(PatchLine { kind: PatchKind::Context, text: l.clone() });
            }
        };
        ctx(&mut lines, old_from, first.before.start as usize);
        for k in i..=j {
            let h = &raw[k];
            for l in &old[h.before.start as usize..h.before.end as usize] {
                lines.push(PatchLine { kind: PatchKind::Removed, text: l.clone() });
            }
            for l in &new[h.after.start as usize..h.after.end as usize] {
                lines.push(PatchLine { kind: PatchKind::Added, text: l.clone() });
            }
            if k < j {
                ctx(&mut lines, h.before.end as usize, raw[k + 1].before.start as usize);
            }
        }
        ctx(&mut lines, last.before.end as usize, old_to);

        let old_len = old_to - old_from;
        let new_len = lines.iter().filter(|l| l.kind != PatchKind::Removed).count();
        out.push(Hunk {
            old_start: if old_len == 0 { 0 } else { old_from as u32 + 1 },
            old_len: old_len as u32,
            new_start: if new_len == 0 { 0 } else { new_from as u32 + 1 },
            new_len: new_len as u32,
            lines,
        });
        i = j + 1;
    }
    out
}

/// The per-file patches of `rev` against `base` (or its first parent); binary files have no hunks.
pub(crate) fn patch(
    repo: &gix::Repository,
    base: Option<&str>,
    rev: &str,
) -> Result<Vec<FilePatch>, Error> {
    Ok(sides(repo, base, rev)?
        .into_iter()
        .map(|s| {
            let binary = s.before.contains(&0) || s.after.contains(&0);
            let hunks = if binary { Vec::new() } else { hunks(&s.before, &s.after) };
            FilePatch {
                path: s.path,
                old_path: s.old_path,
                modes: s.modes,
                kind: s.kind,
                binary,
                hunks,
                before: full_text(&s.before),
                after: full_text(&s.after),
            }
        })
        .collect())
}
