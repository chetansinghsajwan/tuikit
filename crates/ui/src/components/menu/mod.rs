//! The which-key menu: the popup that lists what can follow the leader key typed so far.

use crate::components::Context;
use crate::components::popup::Popup;
use keymap::Menu;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

/// Size of the Quick Keys popup, border included: 44 columns and three quarters of the height
/// (at most 36 rows), the same at every level; smaller only on a small screen.
pub const WIDTH: u16 = 44;

/// Height of the Quick Keys popup for a screen of this height; see `WIDTH`.
pub fn height(screen_height: u16) -> u16 {
    (screen_height * 3 / 4).clamp(8, 36).min(screen_height.saturating_sub(1))
}

/// Draw the which-key popup in the centre of `area`: a pane titled with the keys
/// typed so far, one row per option (`key  name`, groups marked with `▸`).
pub fn render(area: Rect, buf: &mut Buffer, cx: &Context, menu: &Menu) {
    let theme = cx.theme;
    if menu.entries.is_empty() || area.width < 12 || area.height < 4 {
        return;
    }

    let c = &theme.colors;

    let key_w = menu.entries.iter().map(|e| e.key.chars().count()).max().unwrap_or(1);
    // A fixed size, so the popup does not jump between levels (smaller only on a small screen).
    let width = WIDTH.min(area.width);
    let height = height(area.height);

    let Some(inner) = Popup::new(&menu.title).size(width, height).draw(cx, area, buf) else {
        return;
    };

    for (i, e) in menu.entries.iter().take(usize::from(inner.height)).enumerate() {
        let mut spans = vec![
            Span::styled(
                format!("{:<key_w$}", e.key),
                Style::new().fg(c.warning.into()).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  ", Style::new()),
            Span::styled(
                e.name.clone(),
                Style::new().fg(if e.group { c.accent } else { c.fg }.into()),
            ),
        ];
        if e.group {
            spans.push(Span::styled(" ▸", Style::new().fg(c.muted.into())));
        }
        Paragraph::new(Line::from(spans))
            .render(Rect { y: inner.y + i as u16, height: 1, ..inner }, buf);
    }
}

#[cfg(test)]
mod tests;
