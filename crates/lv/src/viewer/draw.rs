//! Drawing the viewer: the columns, a row, the line of facts above the rows and the footer.

use super::{Mode, Viewer};
use crate::level::Level;
use crate::record::{Record, stamp};
use crate::relative::Relative;
use crate::search::Search;
use crate::source::Source;
use crate::zone;
use jiff::Timestamp;
use jiff::tz::TimeZone;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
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

/// Which optional columns are drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Columns {
    pub time: bool,
    pub relative: bool,
    pub subject: bool,
}

/// The columns: the serial number, the time, the time relative to something, the level, the subject
/// and the message. When narrow they drop in this order: the serial number, the subject, the
/// relative time, the time, the level; the message never drops.
fn columns(shown: Columns) -> Vec<Column> {
    let mut columns =
        vec![Column::new("serial", "#", Width::Fit { max: 10 }).right().muted().priority(5)];
    if shown.time {
        columns.push(Column::new("time", "TIME", Width::Fixed(18)).muted().priority(2));
    }
    if shown.relative {
        columns.push(
            Column::new("relative", "RELATIVE", Width::Fit { max: 12 }).right().muted().priority(3),
        );
    }
    columns.push(Column::new("level", "LEVEL", Width::Fixed(5)).priority(1));
    if shown.subject {
        columns.push(Column::new("subject", "SUBJECT", Width::Fit { max: 24 }).muted().priority(4));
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
pub(super) fn message(cx: &ui::Context, text: &str, search: Option<&Search>) -> Vec<Span<'static>> {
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

/// What the rows are drawn from, besides the index of each.
struct Rows<'a> {
    source: &'a Source,
    search: Option<&'a Search>,
    zone: &'a TimeZone,
    columns: Columns,
    relative: Relative,

    /// The moment the screen is drawn, for times counted from now.
    now: Timestamp,
}

/// The row of record `index`; `above` is the record of the row above it, if any. Its identity is
/// its serial number, so it never flashes as records arrive.
fn row(cx: &ui::Context, rows: &Rows, index: usize, above: Option<usize>) -> Row {
    let c = &cx.theme.colors;
    let level = rows.source.level(index);
    let (color, is_tinted) = match level {
        Level::Fatal | Level::Error => (c.error, true),
        Level::Warn => (c.warning, true),
        Level::Info => (c.info, false),
        Level::Debug | Level::Trace | Level::Unknown => (c.muted, false),
    };
    let record = Record::parse(&rows.source.text(index));

    let mut cells = vec![Cell::from(Span::raw((index + 1).to_string()))];
    if rows.columns.time {
        cells.push(Cell::from(Span::raw(
            record.time.map(|time| stamp::show(time, rows.zone)).unwrap_or_default(),
        )));
    }
    if rows.columns.relative {
        let before = (rows.relative == Relative::Previous)
            .then(|| above.and_then(|above| Record::parse(&rows.source.text(above)).time))
            .flatten();
        cells.push(Cell::from(Span::raw(
            record.time.map(|time| rows.relative.text(time, before, rows.now)).unwrap_or_default(),
        )));
    }
    cells.push(Cell::from(Span::styled(level.label(), Style::new().fg(color.into()))));
    if rows.columns.subject {
        cells.push(Cell::from(Span::raw(record.subject.clone())));
    }
    cells.push(Cell::new(message(cx, &record.message, rows.search)));
    Row {
        id: index as u64 + 1,
        content: 1,
        cells,
        tint: is_tinted.then(|| color.into()),
        ..Row::default()
    }
}

impl Viewer {
    /// The body: the rows, and under them the preview when it is on and there is room.
    pub(super) fn draw_body(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        /// The fewest rows the list and the preview keep.
        const LIST_MIN: u16 = 8;
        const PREVIEW_MIN: u16 = 6;

        let preview_height = (area.height * 2 / 5).max(PREVIEW_MIN);
        if !self.show_preview || area.height < LIST_MIN + preview_height + cx.theme.layout.gap {
            self.draw_list(cx, area, buf);
            return;
        }
        let parts = ui::layout::rows(
            cx,
            area,
            &[Constraint::Min(LIST_MIN), Constraint::Length(preview_height)],
        );
        self.draw_list(cx, parts[0], buf);
        self.draw_preview(cx, parts[1], buf);
    }

    /// The pane: a line of facts, then the rows.
    fn draw_list(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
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
        let shown_columns = self.columns();
        if shown_columns.time || shown_columns.relative {
            facts.push_str(&format!("  times in {}", zone::name(&self.zone)));
        }
        if shown_columns.relative {
            facts.push_str(&format!("  relative to {}", self.relative.name()));
        }

        let mut spans = vec![Span::styled(facts, muted)];
        if self.is_following {
            spans.push(Span::styled("  following", Style::new().fg(c.success.into())));
        }

        Paragraph::new(Line::from(spans)).render(Rect { height: 1, ..inner }, buf);
        let rows = Rect { y: inner.y + 1, height: inner.height - 1, ..inner };

        let empty = if total == 0 { "no logs yet" } else { "nothing matches" };
        let drawn = Rows {
            source: &self.source,
            search: self.search.as_ref(),
            zone: &self.zone,
            columns: shown_columns,
            relative: self.relative,
            now: Timestamp::now(),
        };
        let shown = &self.shown;
        let record_at = |i: usize| shown.as_ref().map_or(i, |shown| shown[i]);
        self.list
            .view(count, &columns(shown_columns), |i| {
                row(cx, &drawn, record_at(i), i.checked_sub(1).map(record_at))
            })
            .header(true)
            .empty(empty)
            .pane(area)
            .focused(true)
            .render(cx, rows, buf);
    }

    /// The popup of the prompt being typed, over the whole screen; the search has none.
    pub(super) fn draw_prompt_popup(&self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        let Mode::Prompt(ask, input) = &self.mode else { return };
        let Some(title) = ask.popup_title() else { return };
        ui::components::prompt::popup(cx, title, input, area, buf);
    }

    /// The footer line: the search being typed, a message, or the hints.
    pub(super) fn draw_footer(&self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        let footer = match &self.mode {
            Mode::Prompt(super::Ask::Search, input) => Footer::Prompt {
                label: "/",
                text: input.value().into(),
                cursor: input.visual_cursor(),
            },
            Mode::Prompt(..) => Footer::Hint(String::new()),
            Mode::Normal => match &self.message {
                Some(notice) => Footer::Notice(notice),
                None => Footer::Hint(
                    "/ search  n N next prev  l level  g go to  p preview  f follow  ? help  q quit"
                        .to_string(),
                ),
            },
        };
        footer.render(cx, area, buf);
    }
}
