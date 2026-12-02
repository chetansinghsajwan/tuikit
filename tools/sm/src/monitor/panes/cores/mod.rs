//! The CPU tab's grid of history graphs: one small graph per core, with its number and load above.

use super::super::Monitor;
use super::super::glide::shown;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ui::components::graph::{self, Grid, GridCell};

/// The rows the graph of the whole machine keeps before the cores take the rest.
const LEAST_MAIN_ROWS: u16 = 3;

/// The rows of the CPU pane that the grid of core graphs cannot use: the line of facts and the
/// graph of the whole machine over it.
const ROWS_ABOVE: u16 = 1 + LEAST_MAIN_ROWS;

/// The layout of the graphs of `core_count` cores for a pane `width` cells wide with `height` rows
/// free, or `None` when there is no room for graphs (the pane then shows bars).
pub(super) fn core_grid(width: u16, height: u16, core_count: usize) -> Option<Grid> {
    Grid::fit(width, height.saturating_sub(ROWS_ABOVE), core_count)
}

impl Monitor {
    /// Draws the core graphs in `area`.
    pub(super) fn draw_core_graphs(
        &self,
        cx: &ui::Context,
        buf: &mut Buffer,
        area: Rect,
        grid: &Grid,
    ) {
        let theme = cx.theme;
        let cells = self.sampler.core_history.iter().enumerate().map(|(i, ring)| {
            let load = shown(&self.glide.cores, i, self.frame_time, ring.last());
            GridCell {
                label: i.to_string(),
                value: format!("{:.0}%", load * 100.0),
                value_color: graph::heat(theme, load),
                values: ring.values(),
            }
        });
        grid.draw(cx, buf, area, cells, |v| graph::heat(theme, v));
    }
}

/// Tests for the core graphs.
#[cfg(test)]
mod tests;
