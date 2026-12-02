//! Git decoration shared by the renderers: the colors of changes, and the repository behind a path.

use ratatui::style::Color;
use std::path::Path;
use ui::Theme;

pub(crate) use git_core::{Kind, LineKind, PatchKind, Repo, Status};

/// The theme color of a file change kind.
pub fn kind_color(theme: &Theme, kind: Kind) -> Color {
    let g = &theme.colors.git;
    match kind {
        Kind::Added => g.added,
        Kind::Modified | Kind::Typechange => g.modified,
        Kind::Deleted => g.deleted,
        Kind::Renamed => g.renamed,
        Kind::Untracked => g.untracked,
        Kind::Conflict => g.conflict,
    }
    .into()
}

/// The theme color of a changed line kind (added, modified, deleted).
pub(crate) fn line_color(theme: &Theme, kind: LineKind) -> Color {
    let g = &theme.colors.git;
    match kind {
        LineKind::Added => g.added,
        LineKind::Modified => g.modified,
        LineKind::Deleted => g.deleted,
    }
    .into()
}

/// The repo containing `path` and its status, computed once.
pub(crate) fn load(path: &Path) -> Option<(Repo, Status)> {
    let repo = Repo::discover(path)?;
    let status = repo.status().ok()?;
    Some((repo, status))
}

/// Row tint: the git color at 18% over the background.
pub(crate) fn tint(theme: &Theme, color: Color) -> Color {
    ui::mix(color, theme.colors.bg.into(), 18)
}
