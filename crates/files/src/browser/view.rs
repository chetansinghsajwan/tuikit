//! What the list shows: hidden and ignored files, the columns, tables as text, refresh.

use super::*;

impl Browser {
    /// Runs one of this domain's commands by id.
    pub(super) fn run_view_command(&mut self, id: &str) -> Outcome {
        match id {
            "view.show_ignored" => {
                self.show_ignored = !self.show_ignored;
                self.rebuild();
            }
            "view.show_hidden" => {
                self.opts.hidden = !self.opts.hidden;
                self.rebuild();
            }
            "view.tables_as_text" => {
                self.preview_view.raw_tables = !self.preview_view.raw_tables;
                self.show_message(
                    if self.preview_view.raw_tables {
                        "tables show as text"
                    } else {
                        "tables show as tables"
                    },
                    false,
                );
            }
            "view.columns" => {
                self.opts.columns = self.opts.columns.cycle();
                self.show_message(self.opts.columns.label(), false);
            }
            "view.refresh" => self.refresh(),
            _ => {}
        }
        Outcome::None
    }
}
