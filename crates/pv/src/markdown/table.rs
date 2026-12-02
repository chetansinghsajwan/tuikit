use crate::layout::{Table, table_lines};
use pulldown_cmark::Alignment;
use ratatui::text::Line;

impl super::state::Out {
    /// Open a table.
    pub(super) fn start_table(&mut self, aligns: Vec<Alignment>) {
        self.flush();
        self.table = Some(Table {
            aligns,
            head: Vec::new(),
            rows: Vec::new(),
            row: Vec::new(),
            in_head: false,
        });
    }

    /// Open the head row.
    pub(super) fn start_table_head(&mut self) {
        if let Some(t) = self.table.as_mut() {
            t.in_head = true;
        }
    }

    /// Open a cell.
    pub(super) fn start_table_cell(&mut self) {
        self.words.clear();
    }

    /// Close a cell.
    pub(super) fn end_table_cell(&mut self) {
        let cell = std::mem::take(&mut self.words);
        if let Some(t) = self.table.as_mut() {
            t.row.push(cell);
        }
    }

    /// Close the head row.
    pub(super) fn end_table_head(&mut self) {
        if let Some(t) = self.table.as_mut() {
            t.head = std::mem::take(&mut t.row);
            t.in_head = false;
        }
    }

    /// Close a row.
    pub(super) fn end_table_row(&mut self) {
        if let Some(t) = self.table.as_mut() {
            let row = std::mem::take(&mut t.row);
            t.rows.push(row);
        }
    }

    /// Close a table: draw it.
    pub(super) fn end_table(&mut self, cx: &ui::Context) {
        if let Some(t) = self.table.take() {
            let room = self.width.saturating_sub(self.prefix_width());
            for spans in table_lines(&t, cx, room) {
                self.push_line(spans);
            }
            self.lines.push(Line::default());
        }
    }
}
