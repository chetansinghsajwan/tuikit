use crate::git::PatchKind;
use git_core::FilePatch;

/// The files the reader folded or unfolded by hand (a file that folds by itself, a lockfile say, is
/// in here when opened). The caller keeps one per preview pane, in its `View`.
#[derive(Debug, Clone, Default)]
pub struct Folds {
    toggled: std::collections::HashSet<String>,
}

impl Folds {
    /// Folds the file `path` of the patch, or unfolds it.
    pub fn toggle(&mut self, path: &str) {
        if !self.toggled.remove(path) {
            self.toggled.insert(path.to_string());
        }
    }

    /// Forgets the hand-made folds (another commit is shown).
    pub fn clear(&mut self) {
        self.toggled.clear();
    }
}

/// Files nobody reads line by line: lockfiles, minified and generated output, and anything that changes this much.
pub(super) const BIG_FILE: usize = 400;

/// Whether a file starts folded: lockfiles, minified or generated output, or a huge change.
pub(super) fn folds_by_itself(f: &FilePatch, changed: usize) -> bool {
    let name = f.path.rsplit('/').next().unwrap_or(&f.path);
    let generated = [
        "Cargo.lock",
        "package-lock.json",
        "yarn.lock",
        "pnpm-lock.yaml",
        "flake.lock",
        "poetry.lock",
        "go.sum",
        "composer.lock",
        "Gemfile.lock",
    ]
    .contains(&name)
        || name.ends_with(".min.js")
        || name.ends_with(".min.css")
        || name.ends_with(".map");
    generated || changed > BIG_FILE
}

/// Whether the file is drawn as its header only.
pub(super) fn is_folded(f: &FilePatch, changed: usize, folds: &Folds) -> bool {
    folds_by_itself(f, changed) != folds.toggled.contains(&f.path)
}

/// Added and removed lines of a file.
pub(super) fn counts(f: &FilePatch) -> (usize, usize) {
    let (mut a, mut r) = (0, 0);
    for l in f.hunks.iter().flat_map(|h| &h.lines) {
        match l.kind {
            PatchKind::Added => a += 1,
            PatchKind::Removed => r += 1,
            PatchKind::Context => {}
        }
    }
    (a, r)
}
