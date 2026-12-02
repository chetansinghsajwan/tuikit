//! The CPU tab's grid of history graphs: one small graph per core, with its label and load above.

use super::super::Monitor;
use super::super::glide::shown;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ui::components::graph;

/// The cells one column of core graphs takes before the tab adds another column.
const CELL_WIDTH: u16 = 28;

/// The most columns of core graphs.
const MOST_COLUMNS: u16 = 6;

/// The rows of one core's cell at most: a header line and the graph under it.
const MOST_CELL_HEIGHT: u16 = 9;

/// The rows of one core's cell at least: a header line and a one-row graph.
const LEAST_CELL_HEIGHT: u16 = 2;

/// The rows the graph of the whole machine keeps before the cores take the rest.
const LEAST_MAIN_ROWS: u16 = 3;

/// A gap of two cells between the columns keeps a value off the next label.
const COLUMN_GAP: u16 = super::super::GAP;

/// How the core graphs are laid out: how many columns, how many rows a cell has and how many cells
/// stand in a column.
pub(super) struct CoreGrid {
    columns: u16,
    cell_height: u16,
    row_count: u16,
}

impl CoreGrid {
    /// The layout for `core_count` cores in a pane `width` cells wide with `height` rows free, or
    /// `None` when the cells would be under the least height (the pane then shows bars).
    pub(super) fn fit(width: u16, height: u16, core_count: usize) -> Option<CoreGrid> {
        if core_count == 0 {
            return None;
        }

        let columns = (width / CELL_WIDTH).clamp(2, MOST_COLUMNS);
        let row_count = (core_count as u16).div_ceil(columns);
        let free = height.saturating_sub(1 + LEAST_MAIN_ROWS);
        let cell_height = (free / row_count).min(MOST_CELL_HEIGHT);

        (cell_height >= LEAST_CELL_HEIGHT).then_some(CoreGrid { columns, cell_height, row_count })
    }

    /// The rows the whole grid takes.
    pub(super) fn height(&self) -> u16 {
        self.cell_height * self.row_count
    }
}

impl Monitor {
    /// Draws the core graphs in `area`, filling one column of cells at a time.
    pub(super) fn draw_core_graphs(
        &self,
        cx: &ui::Context,
        buf: &mut Buffer,
        area: Rect,
        grid: &CoreGrid,
    ) {
        let theme = cx.theme;
        let muted = Style::new().fg(theme.colors.muted.into());
        let cell_width = area.width.saturating_sub(COLUMN_GAP * (grid.columns - 1)) / grid.columns;

        for (i, ring) in self.sampler.core_history.iter().enumerate() {
            let row = i as u16 % grid.row_count;
            let column = i as u16 / grid.row_count;
            if column >= grid.columns {
                break;
            }

            let x = column * (cell_width + COLUMN_GAP);
            let cell = Rect {
                x: area.x + x,
                y: area.y + row * grid.cell_height,
                width: if column == grid.columns - 1 { area.width - x } else { cell_width },
                height: grid.cell_height,
            };

            // The header: the core's number on the left, its load on the right.
            let load = shown(&self.glide.cores, i, self.frame_time, ring.last());
            let value = format!("{:.0}%", load * 100.0);
            let value_x = cell.right().saturating_sub(value.len() as u16).max(cell.x);
            buf.set_stringn(cell.x, cell.y, i.to_string(), usize::from(cell.width), muted);
            buf.set_stringn(
                value_x,
                cell.y,
                &value,
                usize::from(cell.right() - value_x),
                Style::new().fg(graph::heat(theme, load)),
            );

            let plot = Rect { y: cell.y + 1, height: cell.height - 1, ..cell };
            graph::history(buf, plot, &ring.values(), |v| graph::heat(theme, v));
        }
    }
}

/// Tests for the layout of the core graphs.
#[cfg(test)]
mod tests;
