//! The entries of a folder: what is read about each, in what order, and the git sign it gets.

use crate::git::{Kind, Repo, Status};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// One entry of a folder, with what the row needs to show.
pub(super) struct Entry {
    pub(super) name: String,
    pub(super) is_dir: bool,
    pub(super) mode: u32,
    pub(super) mtime: Option<SystemTime>,
    pub(super) size: u64,
    pub(super) path: std::path::PathBuf,
}

impl Entry {
    /// The entry called `name` at `path`, from its metadata.
    pub(super) fn new(name: String, md: &fs::Metadata, path: PathBuf) -> Entry {
        #[cfg(unix)]
        let mode = std::os::unix::fs::PermissionsExt::mode(&md.permissions());

        #[cfg(not(unix))]
        let mode = 0;
        Entry { name, is_dir: md.is_dir(), mode, mtime: md.modified().ok(), size: md.len(), path }
    }
}

/// `entries` with the folders first, each group by name without regard to case.
pub(super) fn sort_entries(entries: &mut [Entry]) {
    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// The entries of `dir`: dot files too, but not what git ignores, and never `.git`.
pub(super) fn entries(dir: &Path) -> Vec<Entry> {
    let walk = ignore::WalkBuilder::new(dir)
        .max_depth(Some(1))
        .hidden(false)
        .filter_entry(|e| e.file_name() != ".git")
        .build();
    let mut v: Vec<Entry> = walk
        .flatten()
        .filter(|e| e.depth() == 1)
        .filter_map(|e| {
            let md = e.metadata().ok()?;
            Some(Entry::new(e.file_name().to_string_lossy().into_owned(), &md, e.into_path()))
        })
        .collect();
    sort_entries(&mut v);
    v
}

/// Git sign for an entry: a file's own state, or a dot for a folder with changes beneath it.
pub(super) fn state_of(e: &Entry, ctx: &Option<(Repo, Status)>) -> Option<(char, Kind)> {
    let (repo, status) = ctx.as_ref()?;
    let rel_path = repo.relative(&e.path)?;
    if e.is_dir {
        status.dir(&rel_path).map(|k| (k.letter(), k))
    } else {
        status.get(&rel_path)?.sign()
    }
}
