//! The diff of one file, staged or not.

use super::*;

impl Repo {
    /// The bytes of `rel_path` as staged in the index, `None` if it is not staged; `Err` when the
    /// index or the blob cannot be read (that is not the same as "not staged").
    pub(super) fn index_blob(&self, rel_path: &Path) -> Result<Option<Vec<u8>>, Error> {
        let index = self.repo.index_or_empty().map_err(err)?;
        let Some(name) = rel_path.to_str() else {
            return Err(err(format!("the path is not UTF-8: {}", rel_path.display())));
        };
        let Some(entry) = index.entry_by_path(name.into()) else { return Ok(None) };

        let blob = self.repo.find_blob(entry.id).map_err(err)?;
        Ok(Some(blob.detach().data))
    }

    /// The diff of one file (path relative to the work tree) on `side`; inside a submodule it is
    /// the submodule's own diff.
    pub fn diff_file(&self, rel_path: &Path, side: Side) -> Result<FilePatch, Error> {
        if let Some((repo, inner)) = self.owner(rel_path) {
            return repo.diff_file(&inner, side);
        }
        let (before, after, kind) = match side {
            Side::Staged => {
                let before = head_blob(&self.repo, rel_path);
                let after = self.index_blob(rel_path)?;
                let kind = match (&before, &after) {
                    (None, _) => Kind::Added,
                    (_, None) => Kind::Deleted,
                    _ => Kind::Modified,
                };
                (before.unwrap_or_default(), after.unwrap_or_default(), kind)
            }
            Side::Unstaged => {
                let before = self.index_blob(rel_path)?;
                // Only a missing file is deleted; one that cannot be read is an error, not a diff.
                let after = match std::fs::read(self.root.join(rel_path)) {
                    Ok(bytes) => Some(bytes),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                    Err(e) => return Err(err(e)),
                };
                let kind = match (&before, &after) {
                    (None, _) => Kind::Untracked,
                    (_, None) => Kind::Deleted,
                    _ => Kind::Modified,
                };
                (before.unwrap_or_default(), after.unwrap_or_default(), kind)
            }
        };
        let binary = before.contains(&0) || after.contains(&0);
        Ok(FilePatch {
            path: rel_path.to_string_lossy().into_owned(),
            old_path: None,
            modes: None,
            kind,
            binary,
            hunks: if binary { Vec::new() } else { hunks(&before, &after) },
            before: crate::history::full_text(&before),
            after: crate::history::full_text(&after),
        })
    }
}
