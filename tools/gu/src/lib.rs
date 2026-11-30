//! `gu`: a multi-pane git screen (lazygit's layout): files, branches, commits
//! and stashes on the left, the diff or commit of the highlighted entry on the
//! right. Built on `git-core` (reads through gix, changes through the `git` command
//! line), `git-panel` (the files pane), `pv` (previews) and `ui` (every look).

/// The screen: its state, events and drawing.
mod app;

/// The commands of each pane and their default keys.
mod keys;

pub use app::{App, Outcome};
pub use keys::{GROUPS, contexts};
