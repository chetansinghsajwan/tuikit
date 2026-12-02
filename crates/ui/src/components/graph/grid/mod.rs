//! A grid of small history graphs: one cell per series (a CPU core, a disk, a network interface),
//! each with its label and latest value above its graph, laid out in as many columns as the width
//! holds. The grid decides the columns and the cell height from the room it is given; the caller
//! passes the series.

use super::history;
use crate::components::Context;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

/// The cells one column of the grid takes before another column is added.
const CELL_WIDTH: u16 = 28;

/// The fewest columns of the grid.
const LEAST_COLUMNS: u16 = 2;

/// The most columns of the grid.
const MOST_COLUMNS: u16 = 6;

/// The rows of one cell at most: a header line and the graph under it.
const MOST_CELL_HEIGHT: u16 = 9;

/// The rows of one cell at least: a header line and a one-row graph.
const LEAST_CELL_HEIGHT: u16 = 2;

/// A gap of two cells between the columns keeps a value off the next label.
const COLUMN_GAP: u16 = 2;

/// One series in the grid.
pub struct GridCell {
    /// The name at the left of the header.
    pub label: String,

    /// The latest value, at the right of the header.
    pub value: String,

    /// The color of the value.
    pub value_color: Color,

    /// The history, each value 0 to 1, oldest first.
    pub values: Vec<f32>,
}

/// How a set of cells is laid out: how many columns, how many rows a cell has and how many cells
/// stand in a column.
pub struct Grid {
    columns: u16,
    cell_height: u16,
    row_count: u16,
}

impl Grid {
    /// The layout for `cell_count` cells in an area `width` cells wide with `height` rows free, or
    /// `None` when the cells would be under the least height (the caller then shows something
    /// smaller, such as bars).
    pub fn fit(width: u16, height: u16, cell_count: usize) -> Option<Grid> {
        if cell_count == 0 {
            return None;
        }

        let columns = (width / CELL_WIDTH).clamp(LEAST_COLUMNS, MOST_COLUMNS);
        let row_count = (cell_count as u16).div_ceil(columns);
        let cell_height = (height / row_count).min(MOST_CELL_HEIGHT);

        (cell_height >= LEAST_CELL_HEIGHT).then_some(Grid { columns, cell_height, row_count })
    }

    /// The rows the whole grid takes.
    pub fn height(&self) -> u16 {
        self.cell_height * self.row_count
    }

    /// Draws `cells` in `area`, filling one column at a time. A cell's graph is colored by
    /// `color` from the level it reaches (see `history`).
    pub fn draw(
        &self,
        cx: &Context,
        buf: &mut Buffer,
        area: Rect,
        cells: impl IntoIterator<Item = GridCell>,
        color: impl Fn(f32) -> Color,
    ) {
        let muted = Style::new().fg(cx.theme.colors.muted.into());
        let cell_width = area.width.saturating_sub(COLUMN_GAP * (self.columns - 1)) / self.columns;

        for (i, item) in cells.into_iter().enumerate() {
            let row = i as u16 % self.row_count;
            let column = i as u16 / self.row_count;
            if column >= self.columns {
                break;
            }

            let x = column * (cell_width + COLUMN_GAP);
            let cell = Rect {
                x: area.x + x,
                y: area.y + row * self.cell_height,
                width: if column == self.columns - 1 { area.width - x } else { cell_width },
                height: self.cell_height,
            };

            // The header: the label on the left, the value on the right.
            let value_x = cell.right().saturating_sub(item.value.len() as u16).max(cell.x);
            buf.set_stringn(cell.x, cell.y, &item.label, usize::from(cell.width), muted);
            buf.set_stringn(
                value_x,
                cell.y,
                &item.value,
                usize::from(cell.right() - value_x),
                Style::new().fg(item.value_color),
            );

            let plot = Rect { y: cell.y + 1, height: cell.height - 1, ..cell };
            history(buf, plot, &item.values, &color);
        }
    }
}

#[cfg(test)]
mod tests;
