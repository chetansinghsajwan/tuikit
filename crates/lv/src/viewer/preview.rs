//! The preview: the whole log under the cursor, wrapped to the pane, for a message too long for its
//! row. It scrolls with the shared preview keys and the wheel.

use super::Viewer;
use super::draw::message;
use crate::level::Level;
use crate::record::{Record, stamp};
use crate::search::Search;
use jiff::tz::TimeZone;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use ui::Pane;

/// The lines of the preview of a log: what it says about itself, a blank line, then its message
/// wrapped to `width`. A message with its own colors is not wrapped, as its escape codes would
/// count as text.
fn lines(
    cx: &ui::Context,
    record: &Record,
    level: Level,
    serial: usize,
    zone: &TimeZone,
    search: Option<&Search>,
    width: u16,
) -> Vec<Line<'static>> {
    let c = &cx.theme.colors;
    let muted = Style::new().fg(c.muted.into());
    let level_color = match level {
        Level::Fatal | Level::Error => c.error,
        Level::Warn => c.warning,
        Level::Info => c.info,
        Level::Debug | Level::Trace | Level::Unknown => c.muted,
    };

    let mut about = vec![Span::styled(format!("#{serial}"), muted)];
    if let Some(time) = record.time {
        about.push(Span::styled(format!("  {}", stamp::show_full(time, zone)), muted));
    }
    if level != Level::Unknown {
        about.push(Span::styled(
            format!("  {}", level.label()),
            Style::new().fg(level_color.into()),
        ));
    }
    if !record.subject.is_empty() {
        about.push(Span::styled(format!("  {}", record.subject), muted));
    }

    let mut lines = vec![Line::from(about), Line::default()];
    if record.message.contains('\x1b') {
        lines.extend(ui::ansi::parse(&record.message));
    } else {
        for line in ui::text::wrap(&record.message, usize::from(width)) {
            lines.push(Line::from(message(cx, &line, search)));
        }
    }
    lines
}

impl Viewer {
    /// Draws the preview of the log under the cursor in `area`.
    pub(super) fn draw_preview(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        let inner = Pane::new().title("preview").focused(false).draw(cx, area, buf);
        if inner.is_empty() {
            return;
        }
        let Some(index) = self.selected_record() else {
            Paragraph::new(Span::styled(
                "nothing to preview",
                Style::new().fg(cx.theme.colors.muted.into()),
            ))
            .render(inner, buf);
            return;
        };
        if self.preview_for != Some(index) {
            self.preview_scroll.reset();
            self.preview_for = Some(index);
        }

        let record = Record::parse(&self.source.text(index));
        let lines = lines(
            cx,
            &record,
            self.source.level(index),
            index + 1,
            &self.zone,
            self.search.as_ref(),
            inner.width,
        );
        self.preview_scroll.view(inner, lines.len());
        Paragraph::new(self.preview_scroll.window(&lines).to_vec()).render(inner, buf);
    }
}
