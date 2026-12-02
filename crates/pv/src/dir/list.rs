//! A folder as a flat list, `ls -l` style.

use super::entry::{Entry, sort_entries, state_of};
use super::row::{Extra, row};
use crate::git;
use crate::{Error, Options};
use ratatui::text::Line;
use std::fs;
use std::path::Path;

/// The folder's own entries as a flat list, `ls -l` style: every entry (dot files and git-ignored ones too,
/// never `.git`), folders first, with permissions, size, age and the git sign. Rows through the common file row.
pub(crate) fn list(
    path: &Path,
    cx: &ui::Context,
    opts: &Options,
) -> Result<Vec<Line<'static>>, Error> {
    let git = if opts.git { git::load(path) } else { None };
    let mut v: Vec<Entry> = fs::read_dir(path)?
        .flatten()
        .filter(|e| e.file_name() != ".git")
        .filter_map(|e| {
            let md = e.metadata().ok()?;
            Some(Entry::new(e.file_name().to_string_lossy().into_owned(), &md, e.path()))
        })
        .collect();
    sort_entries(&mut v);
    Ok(v.iter()
        .map(|e| row(0, false, e, opts, state_of(e, &git), cx, Extra { note: None, size: true }))
        .collect())
}
