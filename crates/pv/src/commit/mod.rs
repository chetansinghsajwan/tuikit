//! Commit preview: header, message, and the files it changed with line counts.

mod header;
mod summary;

use crate::diff::{self, Anchors};
use crate::git::Repo;
use crate::{Error, Options, View};
use git_core::FilePatch;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use std::path::Path;

/// Most lines drawn when the caller gives no height.
const MAX_LINES: usize = 4000;

/// A commit, or the difference between two: `base` against `rev` (with `None`, `rev` against its parent). `to_label` names the
/// `rev` side in the header when it is not a commit of its own (the work tree).
pub(crate) fn render_range_marked(
    root: &Path,
    base: Option<&str>,
    rev: &str,
    to_label: Option<&str>,
    cx: &ui::Context,
    opts: &Options,
    view: &View,
) -> Result<(Vec<Line<'static>>, Anchors), Error> {
    let repo = Repo::discover(root).ok_or(Error::NotFound)?;
    let info = repo.commit(rev)?;
    let changes = match base {
        Some(b) => repo.changes_between(b, rev)?,
        None => repo.changes(rev)?,
    };
    let width = opts.width.map(usize::from);

    let mut out = match base {
        Some(b) => header::range_lines(cx, &repo.commit(b)?, &info, to_label),
        None => header::commit_lines(cx, &repo, &info, width),
    };
    out.push(Line::default());
    out.extend(summary::files_lines(cx, &changes, width));

    let limit = opts.height_or(MAX_LINES);
    let mut anchors = Anchors::default();
    if out.len() < limit {
        let patch = match base {
            Some(b) => repo.patch_between(b, rev),
            None => repo.patch(rev),
        };
        match patch {
            Ok(files) => {
                let (lines, a) = diff::render(&files, cx, opts, view, limit - out.len());
                anchors = a.shifted(out.len());
                out.extend(lines);
            }
            Err(e) => {
                log::warn!("cannot compute the patch of {rev}: {e}");
                out.push(Line::from(Span::styled(
                    format!("diff unavailable: {e}"),
                    Style::new().fg(cx.theme.colors.error.into()),
                )));
            }
        }
    }
    out.truncate(limit);
    Ok((out, anchors))
}

/// Preview of one file's uncommitted change in the repository at `root`: `side` picks staged (HEAD
/// against the index) or unstaged (index against the work tree). `rel_path` is relative to the work
/// tree. Also tells where the hunks start.
pub(crate) fn render_file_diff_marked(
    root: &Path,
    rel_path: &Path,
    side: git_core::Side,
    cx: &ui::Context,
    opts: &Options,
    view: &View,
) -> Result<(Vec<Line<'static>>, Anchors), Error> {
    let repo = Repo::discover(root).ok_or(Error::NotFound)?;
    let patch = repo.diff_file(rel_path, side)?;
    let no_changes = !patch.binary && patch.hunks.is_empty();
    Ok(patch_only(std::slice::from_ref(&patch), no_changes, cx, opts, view))
}

/// The diff of `rev` for the files at `prefix` (one file, or every file below a folder; an empty prefix is the
/// whole commit's patch without its header), with where the files and hunks start.
pub(crate) fn render_files_marked(
    root: &Path,
    rev: &str,
    prefix: &str,
    cx: &ui::Context,
    opts: &Options,
    view: &View,
) -> Result<(Vec<Line<'static>>, Anchors), Error> {
    let repo = Repo::discover(root).ok_or(Error::NotFound)?;
    let below = format!("{}/", prefix.trim_end_matches('/'));
    let files: Vec<FilePatch> = repo
        .patch(rev)?
        .into_iter()
        .filter(|f| prefix.is_empty() || f.path == prefix || f.path.starts_with(&below))
        .collect();
    let no_changes = files.is_empty();
    Ok(patch_only(&files, no_changes, cx, opts, view))
}

/// The drawn patch of `files` without a commit around it: the blank separator the patch starts with
/// is dropped, and `no_changes` says so when there is nothing to show.
fn patch_only(
    files: &[FilePatch],
    no_changes: bool,
    cx: &ui::Context,
    opts: &Options,
    view: &View,
) -> (Vec<Line<'static>>, Anchors) {
    let limit = opts.height_or(MAX_LINES);
    let (mut lines, mut anchors) = diff::render(files, cx, opts, view, limit + 1);
    if lines.first().is_some_and(|l| l.spans.is_empty()) {
        lines.remove(0);
        anchors.files.iter_mut().for_each(|m| *m = m.saturating_sub(1));
        anchors.hunks.iter_mut().for_each(|m| *m = m.saturating_sub(1));
    }
    if no_changes {
        lines.push(Line::from(Span::styled(
            "no changes",
            Style::new().fg(cx.theme.colors.muted.into()),
        )));
    }
    lines.truncate(limit);
    (lines, anchors)
}
