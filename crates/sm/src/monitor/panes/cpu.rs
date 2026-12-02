//! The CPU pane: how the machine is doing now, its load over time, and every core.

use super::super::glide::shown;
use super::super::{GAP, Monitor};
use super::cores::CoreGrid;
use crate::format;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;
use ui::Component;
use ui::components::graph;

/// The cells one column of cores takes on the CPU tab, before the tab adds another column.
const CORE_COLUMN_WIDTH: u16 = 36;

/// The most rows the history graph takes; the cores under it keep what they need first.
const GRAPH_ROWS: u16 = 5;

impl Monitor {
    /// The CPU pane: a line of facts, the load of the whole machine over time as a graph, then the
    /// cores as horizontal bars in two columns. On its own tab (`is_full`) the graph takes the room
    /// the cores leave and the cores spread over as many columns as the width holds, each with its
    /// own history graph when there is room for one (else as bars).
    pub(in crate::monitor) fn draw_cpu(
        &self,
        area: Rect,
        buf: &mut Buffer,
        cx: &ui::Context,
        is_full: bool,
    ) {
        let theme = cx.theme;
        let s = &self.sampler.snapshot;
        let inner = Self::pane(cx, buf, area, "cpu", false);
        if inner.height == 0 || inner.width == 0 {
            return;
        }
        let muted = Style::new().fg(theme.colors.muted.into());
        let mut about = format!(
            "  load {:.2} {:.2} {:.2}  up {}",
            s.load.0,
            s.load.1,
            s.load.2,
            format::duration(s.uptime)
        );
        if is_full {
            about.push_str(&format!("  {} cores", s.cores.len()));
            if s.cpu_mhz > 0 {
                about.push_str(&format!("  {:.2} GHz", s.cpu_mhz as f64 / 1000.0));
            }
            if !s.cpu_brand.is_empty() {
                about.push_str(&format!("  {}", s.cpu_brand));
            }
        }
        let facts = vec![
            Span::styled(
                format!("{:.0}%", s.cpu),
                Style::new().fg(graph::heat(theme, s.cpu / 100.0)),
            ),
            Span::styled(about, muted),
        ];
        let rest = Self::info(buf, inner, facts);
        if rest.height == 0 {
            return;
        }
        let grid =
            if is_full { CoreGrid::fit(inner.width, rest.height, s.cores.len()) } else { None };
        let columns = if is_full { (inner.width / CORE_COLUMN_WIDTH).clamp(2, 4) } else { 2 };
        let core_rows = (s.cores.len() as u16).div_ceil(columns);
        let most_graph_rows = if is_full { u16::MAX } else { GRAPH_ROWS };
        let graph_rows = match &grid {
            Some(grid) => rest.height.saturating_sub(grid.height() + 1),
            None => rest.height.saturating_sub(core_rows + 1).clamp(1, most_graph_rows),
        };
        let area = Rect { height: graph_rows.min(rest.height), ..rest };
        let area = graph::axis(cx, buf, area, &[(1.0, "100%"), (0.5, "50%"), (0.0, "0")]);
        let history = self.sampler.cpu_history.values();
        graph::history(buf, area, &history, |v| graph::heat(theme, v));

        let top = rest.y + graph_rows + 1;
        if let Some(grid) = grid {
            let below = Rect { y: top, height: grid.height(), ..rest };
            self.draw_core_graphs(cx, buf, below, &grid);
            return;
        }
        let core_rows = core_rows.min(rest.bottom().saturating_sub(top));
        if core_rows == 0 {
            return;
        }
        // A gap of two cells between the columns keeps a value off the next label.
        let cell_width = inner.width.saturating_sub(GAP * (columns - 1)) / columns;
        for (i, load) in s.cores.iter().enumerate() {
            let row = i as u16 % core_rows;
            let column = i as u16 / core_rows;
            if column >= columns {
                break;
            }
            let x = column * (cell_width + GAP);
            let cell = Rect {
                x: inner.x + x,
                y: top + row,
                width: if column == columns - 1 { inner.width - x } else { cell_width },
                height: 1,
            };
            let ratio = shown(&self.glide.cores, i, self.frame_time, load / 100.0);
            Self::draw_load(cx, buf, cell, &i.to_string(), ratio);
        }
    }

    /// One load on one row: its label, a bar and its percent.
    fn draw_load(cx: &ui::Context, buf: &mut Buffer, area: Rect, label: &str, ratio: f32) {
        let value = format!("{:.0}%", ratio * 100.0);
        graph::MeterRow {
            label,
            label_width: 3,
            ratio: Some(ratio),
            value: &value,
            value_width: 4,
            reversed: false,
        }
        .render(cx, area, buf);
    }
}
