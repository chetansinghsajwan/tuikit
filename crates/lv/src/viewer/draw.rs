//! Drawing the viewer: the columns, a row, the line of facts above the rows and the footer.

use super::{Mode, Viewer};
use crate::level::Level;
use crate::record::{Record, stamp};
use crate::search::Search;
use crate::source::Source;
use jiff::tz::TimeZone;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use ui::components::footer::Footer;
use ui::components::table::{Cell, Column, Row, Width};
use ui::{Component, Pane};

/// Which of the optional columns the log has anything for: a log with no time stamps shows no
/// time column.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Seen {
    pub time: bool,
    pub subject: bool,
}

impl Seen {
    /// Every optional column is there, so there is nothing more to look for.
    pub const BOTH: Seen = Seen { time: true, subject: true };
}

/// The columns: the serial number, the time, the level, the subject and the message. When narrow
/// they drop in this order: the serial number, the subject, the time, the level; the message never
/// drops.
fn columns(seen: Seen) -> Vec<Column> {
    let mut columns =
        vec![Column::new("serial", "#", Width::Fit { max: 10 }).right().muted().priority(4)];
    if seen.time {
        columns.push(Column::new("time", "TIME", Width::Fixed(18)).muted().priority(2));
    }
    columns.push(Column::new("level", "LEVEL", Width::Fixed(5)).priority(1));
    if seen.subject {
        columns.push(Column::new("subject", "SUBJECT", Width::Fit { max: 24 }).muted().priority(3));
    }
    columns.push(Column::new("message", "MESSAGE", Width::Flex(1)).min(10));
    columns
}

/// What replaces a tab, so the columns of a line up the same way on every row.
const TAB: &str = "    ";

/// `text` on one line: a record's lines joined by one blank each, and tabs and other control
/// characters as blanks too, as they would move the cursor of the terminal, not draw.
fn plain(text: &str) -> String {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    let joined = lines.fold(first.trim_end().to_string(), |all, line| all + " " + line.trim());
    joined
        .chars()
        .map(|c| match c {
            '\t' => TAB.to_string(),
            c if c.is_control() => " ".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// The spans of a log's message: its own colors when it has any (escape codes), else plain with
/// the searched text marked.
fn message(cx: &ui::Context, text: &str, search: Option<&Search>) -> Vec<Span<'static>> {
    if text.contains('\x1b') {
        let mut spans = Vec::new();
        for line in ui::ansi::parse(text) {
            if !spans.is_empty() {
                spans.push(Span::raw(" "));
            }
            spans.extend(line.spans);
        }
        return spans;
    }
    let text = plain(text);
    let hits = search.map(|s| s.ranges(&text)).unwrap_or_default();
    let marked = Style::new()
        .fg(cx.theme.colors.accent.into())
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
    let mut spans = Vec::new();
    let mut at = 0;
    for hit in hits {
        if hit.start > at {
            spans.push(Span::raw(text[at..hit.start].to_string()));
        }
        spans.push(Span::styled(text[hit.clone()].to_string(), marked));
        at = hit.end;
    }
    if at < text.len() {
        spans.push(Span::raw(text[at..].to_string()));
    }
    spans
}

/// The row of record `index`. Its identity is its serial number, so it never flashes as records
/// arrive.
fn row(
    cx: &ui::Context,
    source: &Source,
    search: Option<&Search>,
    zone: &TimeZone,
    seen: Seen,
    index: usize,
) -> Row {
    let c = &cx.theme.colors;
    let level = source.level(index);
    let (color, is_tinted) = match level {
        Level::Fatal | Level::Error => (c.error, true),
        Level::Warn => (c.warning, true),
        Level::Info => (c.info, false),
        Level::Debug | Level::Trace | Level::Unknown => (c.muted, false),
    };
    let record = Record::parse(&source.text(index));

    let mut cells = vec![Cell::from(Span::raw((index + 1).to_string()))];
    if seen.time {
        cells.push(Cell::from(Span::raw(
            record.time.map(|time| stamp::show(time, zone)).unwrap_or_default(),
        )));
    }
    cells.push(Cell::from(Span::styled(level.label(), Style::new().fg(color.into()))));
    if seen.subject {
        cells.push(Cell::from(Span::raw(record.subject.clone())));
    }
    cells.push(Cell::new(message(cx, &record.message, search)));
    Row {
        id: index as u64 + 1,
        content: 1,
        cells,
        tint: is_tinted.then(|| color.into()),
        ..Row::default()
    }
}

impl Viewer {
    /// The pane: a line of facts, then the rows.
    pub(super) fn draw_body(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        let name = self.source.name().to_string();
        let inner = Pane::new().title(&name).focused(true).draw(cx, area, buf);
        if inner.height < 3 {
            return;
        }

        let c = &cx.theme.colors;
        let muted = Style::new().fg(c.muted.into());
        let total = self.source.len();
        let count = self.count();

        let mut facts = if count == total {
            format!("{total} logs")
        } else {
            format!("{count} of {total} logs")
        };
        if self.min_level > Level::Unknown {
            facts.push_str(&format!("  level {}+", self.min_level.label().to_ascii_lowercase()));
        }
        if let Some(search) = &self.search {
            facts.push_str(&format!("  search {}", search.text()));
        }

        let mut spans = vec![Span::styled(facts, muted)];
        if self.is_following {
            spans.push(Span::styled("  following", Style::new().fg(c.success.into())));
        }

        Paragraph::new(Line::from(spans)).render(Rect { height: 1, ..inner }, buf);
        let rows = Rect { y: inner.y + 1, height: inner.height - 1, ..inner };

        let empty = if total == 0 { "no logs yet" } else { "nothing matches" };
        let (source, shown, search) = (&self.source, &self.shown, self.search.as_ref());
        let (zone, seen) = (&self.zone, self.seen);
        self.list
            .view(count, &columns(seen), |i| {
                let index = shown.as_ref().map_or(i, |shown| shown[i]);
                row(cx, source, search, zone, seen, index)
            })
            .header(true)
            .empty(empty)
            .pane(area)
            .focused(true)
            .render(cx, rows, buf);
    }

    /// The footer line: the search being typed, a message, or the hints.
    pub(super) fn draw_footer(&self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        let footer = match &self.mode {
            Mode::Search(input) => Footer::Prompt {
                label: "/",
                text: input.value().into(),
                cursor: input.visual_cursor(),
            },
            Mode::Normal => match &self.message {
                Some(notice) => Footer::Notice(notice),
                None => Footer::Hint(
                    "/ search  n N next prev  l level  f follow  g G top bottom  ? help  q quit"
                        .to_string(),
                ),
            },
        };
        footer.render(cx, area, buf);
    }
}
