//! The switches and folds of one preview pane: how a table or a patch is shown right now. The caller
//! owns one per pane and passes it to every preview, so two panes never share a switch.

use crate::diff::Folds;

/// How a preview is shown, as the reader has set it.
#[derive(Debug, Clone, Default)]
pub struct View {
    /// Table files (CSV, spreadsheets) show as plain text instead of a grid.
    pub raw_tables: bool,

    /// Whitespace-only changes of a patch show as unchanged lines.
    pub ignore_whitespace: bool,

    /// The files of a patch the reader folded or unfolded by hand.
    pub folds: Folds,
}
