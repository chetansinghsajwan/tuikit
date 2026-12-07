//! `Choose`: the popup to pick one thing from a short list. Up and Down (or ctrl-n and ctrl-p) move,
//! a digit picks that row, Enter picks the row under the cursor and Esc cancels.

use crate::Pane;
use crate::components::Context;
use crate::components::popup::Popup;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

/// The narrowest a chooser is drawn.
const MIN_WIDTH: u16 = 24;

/// What a key press did to the chooser: left it open, picked a row (its index) or cancelled.
#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    Open,
    Picked(usize),
    Cancel,
}

/// The chooser: a title, the rows and the row under the cursor.
#[derive(Debug)]
pub struct Choose {
    title: String,
    items: Vec<String>,
    cursor: usize,
}

impl Choose {
    /// A chooser titled `title` over `items`, with the cursor on the first row.
    pub fn new(title: &str, items: Vec<String>) -> Choose {
        Choose { title: title.to_string(), items, cursor: 0 }
    }

    /// Handles a key press and says whether the chooser stays open, picked a row or was cancelled.
    pub fn key(&mut self, key: &KeyEvent) -> Choice {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let last = self.items.len().saturating_sub(1);
        match key.code {
            KeyCode::Esc => return Choice::Cancel,
            KeyCode::Enter if !self.items.is_empty() => return Choice::Picked(self.cursor),
            KeyCode::Down => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Char('n') if ctrl => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Char('p') if ctrl => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Char(digit @ '1'..='9') if !ctrl => {
                let index = usize::from(digit as u8 - b'1');
                if index < self.items.len() {
                    return Choice::Picked(index);
                }
            }
            _ => {}
        }
        Choice::Open
    }

    /// Draws the chooser as a popup centred in `area`, one row per item with its number.
    pub fn render(&self, area: Rect, buf: &mut Buffer, cx: &Context) {
        let theme = cx.theme;
        let c = &theme.colors;

        // The border and padding around the rows, measured on the pane instead of guessed.
        let probe = Rect::new(0, 0, 100, 100);
        let content = Pane::new().inner(cx, probe);
        let (chrome_width, chrome_height) =
            (probe.width - content.width, probe.height - content.height);

        // Each row is `n  label`.
        let widest = self.items.iter().map(|item| item.width()).max().unwrap_or(0);
        let text_width = u16::try_from(widest + 3).unwrap_or(u16::MAX);
        let width = text_width.saturating_add(chrome_width).max(MIN_WIDTH);
        let height =
            u16::try_from(self.items.len()).unwrap_or(u16::MAX).saturating_add(chrome_height);

        let Some(inner) = Popup::new(&self.title).size(width, height).draw(cx, area, buf) else {
            return;
        };

        for (i, item) in self.items.iter().take(usize::from(inner.height)).enumerate() {
            let row = Rect { y: inner.y + i as u16, height: 1, ..inner };
            let hovered = i == self.cursor;
            let bar = crate::highlight::bar(theme, hovered, None);
            buf.set_style(row, bar);

            let number = Span::styled(format!("{} ", i + 1), Style::new().fg(c.warning.into()));
            let label = Span::styled(format!(" {item}"), Style::new().fg(c.fg.into()));
            Paragraph::new(Line::from(vec![number, label])).render(row, buf);
        }
    }
}

#[cfg(test)]
mod tests;
