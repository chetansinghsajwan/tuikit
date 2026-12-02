//! Git status: what changed per file, staged and unstaged, and the roll-up per folder that file
//! trees and pickers draw as signs.

use crate::{Error, err};
use gix::bstr::ByteSlice;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// How one path changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Added,
    Modified,
    Deleted,
    Renamed,
    Typechange,
    Untracked,
    Conflict,
}

impl Kind {
    /// The one-letter sign yazi uses: `A`, `M`, `D`, `R`, `?` untracked, `U` conflict.
    pub fn letter(self) -> char {
        match self {
            Kind::Added => 'A',
            Kind::Modified | Kind::Typechange => 'M',
            Kind::Deleted => 'D',
            Kind::Renamed => 'R',
            Kind::Untracked => '?',
            Kind::Conflict => 'U',
        }
    }
}

/// Per-file state: `staged` is HEAD vs index, `unstaged` is index vs work tree
/// (untracked files are `unstaged = Untracked`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileStatus {
    pub staged: Option<Kind>,
    pub unstaged: Option<Kind>,
}

impl FileStatus {
    /// The single most relevant state: conflict, then unstaged, then staged.
    pub fn primary(&self) -> Option<Kind> {
        if self.unstaged == Some(Kind::Conflict) {
            return Some(Kind::Conflict);
        }
        self.unstaged.or(self.staged)
    }
}

/// Repo-wide status, keyed by repo-relative path.
#[derive(Debug, Default)]
pub struct Status {
    files: HashMap<PathBuf, FileStatus>,

    /// Paths of the submodules (a folder that is a repository of its own).
    submodules: std::collections::HashSet<PathBuf>,
}

impl Status {
    /// The status of one repo-relative path, if it changed.
    pub fn get(&self, rel_path: &Path) -> Option<&FileStatus> {
        self.files.get(rel_path)
    }

    /// Every state found beneath a folder, most serious first (conflict, deleted, modified, added,
    /// renamed, untracked), each once: the same order whatever the order of the files is.
    pub fn dir_kinds(&self, rel_path: &Path) -> Vec<Kind> {
        let rank = |k: Kind| match k {
            Kind::Conflict => 0,
            Kind::Deleted => 1,
            Kind::Modified | Kind::Typechange => 2,
            Kind::Added => 3,
            Kind::Renamed => 4,
            Kind::Untracked => 5,
        };
        let mut kinds: Vec<Kind> = self
            .files
            .iter()
            .filter(|(p, _)| p.starts_with(rel_path))
            .filter_map(|(_, s)| s.primary())
            .map(|k| if k == Kind::Typechange { Kind::Modified } else { k })
            .collect();
        kinds.sort_by_key(|k| rank(*k));
        kinds.dedup();
        kinds
    }

    /// The most serious state of a folder (the first of `dir_kinds`); `None` if nothing beneath it changed.
    pub fn dir(&self, rel_path: &Path) -> Option<Kind> {
        self.dir_kinds(rel_path).into_iter().next()
    }

    /// Whether `rel_path` is a submodule: a folder shown and tinted like a file, its change a moved commit or edits inside.
    pub fn is_submodule(&self, rel_path: &Path) -> bool {
        self.submodules.contains(rel_path)
    }

    /// Every changed path with its status.
    pub fn iter(&self) -> impl Iterator<Item = (&Path, &FileStatus)> {
        self.files.iter().map(|(p, s)| (p.as_path(), s))
    }

    /// Whether nothing changed.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The status slot for `path`, created empty on first use, so staged and unstaged parts can be
    /// filled in separately.
    fn entry(&mut self, path: &gix::bstr::BStr) -> &mut FileStatus {
        let p = PathBuf::from(path.to_str_lossy().into_owned());
        self.files.entry(p).or_default()
    }
}

/// Ask `gix` for the whole repo's status (index vs `HEAD`, work tree vs index, untracked files)
/// and fold it into a `Status`.
pub(crate) fn compute(repo: &gix::Repository) -> Result<Status, Error> {
    use gix::status::Item;
    use gix::status::index_worktree::Item as Iw;
    use gix::status::plumbing::index_as_worktree::{Change, EntryStatus};

    let mut out = Status::default();
    if let Ok(Some(subs)) = repo.submodules() {
        out.submodules = subs
            .filter_map(|s| s.path().ok())
            .map(|p| PathBuf::from(p.to_str_lossy().into_owned()))
            .collect();
    }
    let iter = repo
        .status(gix::progress::Discard)
        .map_err(err)?
        .untracked_files(gix::status::UntrackedFiles::Files)
        // Submodules count as changed files (moved commit, dirty work tree), whatever `ignore` says in the config.
        .index_worktree_submodules(gix::status::Submodule::Given {
            ignore: gix::submodule::config::Ignore::None,
            check_dirty: true,
        })
        .into_iter(Vec::new())
        .map_err(err)?;

    for item in iter {
        match item.map_err(err)? {
            Item::IndexWorktree(Iw::Modification { rela_path, status, .. }) => {
                let kind = match status {
                    EntryStatus::Conflict { .. } => Kind::Conflict,
                    EntryStatus::Change(Change::Removed) => Kind::Deleted,
                    EntryStatus::Change(Change::Type { .. }) => Kind::Typechange,
                    EntryStatus::Change(_) => Kind::Modified,
                    EntryStatus::IntentToAdd => Kind::Added,
                    EntryStatus::NeedsUpdate(_) => continue,
                };
                out.entry(rela_path.as_ref()).unstaged = Some(kind);
            }
            Item::IndexWorktree(Iw::DirectoryContents { entry, .. }) => {
                if matches!(entry.status, gix::dir::entry::Status::Untracked) {
                    out.entry(entry.rela_path.as_ref()).unstaged = Some(Kind::Untracked);
                }
            }
            Item::IndexWorktree(Iw::Rewrite { dirwalk_entry, .. }) => {
                out.entry(dirwalk_entry.rela_path.as_ref()).unstaged = Some(Kind::Renamed);
            }
            Item::TreeIndex(change) => {
                use gix::diff::index::Change as C;
                let kind = match &change {
                    C::Addition { .. } => Kind::Added,
                    C::Deletion { .. } => Kind::Deleted,
                    C::Modification { .. } => Kind::Modified,
                    C::Rewrite { .. } => Kind::Renamed,
                };
                out.entry(change.location()).staged = Some(kind);
            }
        }
    }
    Ok(out)
}

impl FileStatus {
    /// One-cell sign for the file's state: unstaged and untracked first, then
    /// staged (`M` modified, `A` added, `D` deleted, `R` renamed, `?` untracked,
    /// `U` conflict, `+` staged change). Shared by every tool that draws git state.
    pub fn sign(&self) -> Option<(char, Kind)> {
        use Kind::*;
        if let Some(k) = self.unstaged {
            let c = match k {
                Conflict => 'U',
                Untracked => '?',
                Deleted => 'D',
                Added => 'A',
                Renamed => 'R',
                Modified | Typechange => 'M',
            };
            return Some((c, k));
        }
        let k = self.staged?;
        let c = match k {
            Added => 'A',
            Deleted => 'D',
            Conflict => 'U',
            _ => '+',
        };
        Some((c, k))
    }
}

#[cfg(test)]
mod dir_tests;

impl Status {
    /// Add what changed inside each submodule, under the submodule's path (so a folder view can
    /// show the changes of the files beneath it). Nested submodules are followed.
    pub(crate) fn add_submodule_changes(&mut self, root: &Path) {
        for sub in self.submodules.clone() {
            let dir = root.join(&sub);
            let repo = match gix::open(&dir) {
                Ok(repo) => repo,
                Err(e) => {
                    // A submodule that was never checked out has no repository: nothing to read.
                    if dir.join(".git").exists() {
                        log::warn!("cannot open the submodule {}: {e}", sub.display());
                    } else {
                        log::debug!("submodule {} is not checked out: {e}", sub.display());
                    }
                    continue;
                }
            };
            let mut inner = match compute(&repo) {
                Ok(inner) => inner,
                Err(e) => {
                    log::warn!("cannot read the status of the submodule {}: {e}", sub.display());
                    continue;
                }
            };
            inner.add_submodule_changes(&dir);
            for (path, st) in inner.files {
                self.files.insert(sub.join(path), st);
            }
            self.submodules.extend(inner.submodules.into_iter().map(|p| sub.join(p)));
        }
    }
}
