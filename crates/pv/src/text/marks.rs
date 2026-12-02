//! The git marks beside the lines of a file: which lines changed against `HEAD`.

use crate::git::{LineKind, Repo};
use std::path::Path;

/// Per-line git marks (index = 0-based line) from changes vs HEAD.
pub(super) fn line_marks(path: &Path, total: usize) -> Vec<Option<(LineKind, char)>> {
    let mut marks = vec![None; total];
    let Some(repo) = Repo::discover(path) else { return marks };
    let changes = match repo.line_changes(path) {
        Ok(changes) => changes,
        Err(e) => {
            log::warn!("cannot read the changed lines of {}: {e}", path.display());
            return marks;
        }
    };
    for c in changes {
        match c.kind {
            LineKind::Deleted => {
                // Removed lines have no row: mark the line after (or the last one).
                if total == 0 {
                    continue;
                }
                let (row, ch) = if (c.start as usize) < total {
                    (c.start as usize, '▔')
                } else {
                    (total - 1, '▁')
                };
                marks[row].get_or_insert((LineKind::Deleted, ch));
            }
            kind => {
                for l in c.start..=c.end {
                    if let Some(m) = marks.get_mut(l as usize - 1) {
                        *m = Some((kind, '▎'));
                    }
                }
            }
        }
    }
    marks
}
