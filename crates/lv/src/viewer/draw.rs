//! Drawing the viewer: the columns, a row, the line of facts above the rows and the footer.

use super::{Mode, Viewer};
use crate::level::Level;
use crate::search::Search;
use crate::source::Source;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use ui::components::footer::Footer;
use ui::components::table::{Cell, Column, Row, Width};
use ui::{Component, Pane};

/// The columns: the line number, the level and the text. The number drops first when narrow, then
/// the level; the text never drops.
fn columns() -> Vec<Column> {
    vec![
        Column::new("line", "LINE", Width::Fit { max: 10 }).right().muted().priority(2),
        Column::new("level", "LEVEL", Width::Fixed(5)).priority(1),
        Column::new("message", "MESSAGE", Width::Flex(1)).min(10),
    ]
}

/// What replaces a tab, so the columns of a line up the same way on every row.
const TAB: &str = "    ";

/// `text` with tabs as blanks and other control characters as blanks too: they would move the
/// cursor of the terminal, not draw.
fn plain(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\t' => TAB.to_string(),
            c if c.is_control() => " ".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// The spans of a line's text: its own colors when it has any (escape codes), else plain with
/// the searched text marked.
fn message(cx: &ui::Context, text: &str, search: Option<&Search>) -> Vec<Span<'static>> {
    if text.contains('\x1b') {
        return ui::ansi::parse(text).into_iter().next().map(|l| l.spans).unwrap_or_default();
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

/// The row of line `line`. Its identity is its line number, so it never flashes as lines arrive.
fn row(cx: &ui::Context, source: &Source, search: Option<&Search>, line: usize) -> Row {
    let c = &cx.theme.colors;
    let level = source.level(line);
    let (color, is_tinted) = match level {
        Level::Fatal | Level::Error => (c.error, true),
        Level::Warn => (c.warning, true),
        Level::Info => (c.info, false),
        Level::Debug | Level::Trace | Level::Unknown => (c.muted, false),
    };
    Row {
        id: line as u64 + 1,
        content: 1,
        cells: vec![
            Cell::from(Span::raw((line + 1).to_string())),
            Cell::from(Span::styled(level.label(), Style::new().fg(color.into()))),
            Cell::new(message(cx, &source.line(line), search)),
        ],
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
            format!("{total} lines")
        } else {
            format!("{count} of {total} lines")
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

        let empty = if total == 0 { "no lines yet" } else { "nothing matches" };
        let (source, shown, search) = (&self.source, &self.shown, self.search.as_ref());
        self.list
            .view(count, &columns(), |i| {
                let line = shown.as_ref().map_or(i, |shown| shown[i]);
                row(cx, source, search, line)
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
