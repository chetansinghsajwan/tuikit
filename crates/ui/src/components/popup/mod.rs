//! `Popup`: the one place a popup over a screen is drawn (the leader menu, the help, the
//! multi-select, a details box). It centres the popup, dims and fades in what lies behind, clears
//! its cells and draws the titled, focused pane; the caller draws its content in the rectangle
//! `draw` returns.

use crate::Pane;
use crate::components::Context;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Clear, Widget};

/// A popup, centred in the area it is drawn over. Without a `size` it takes the theme's
/// `popup_percent` of the area, like a picker over an editor.
pub struct Popup<'a> {
    title: &'a str,
    size: Option<(u16, u16)>,
    min_size: (u16, u16),
}

impl<'a> Popup<'a> {
    /// A popup titled `title`, as big as the theme's `popup_percent` of the area, drawn whatever
    /// its size.
    pub fn new(title: &'a str) -> Self {
        Popup { title, size: None, min_size: (0, 0) }
    }

    /// The popup's width and height, border included. They are cut to the area when it is smaller,
    /// so the popup keeps its size from one frame to the next except on a small screen.
    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.size = Some((width, height));
        self
    }

    /// The smallest width and height the popup is drawn at: below them `draw` draws nothing, as a
    /// popup that small shows nothing worth reading.
    pub fn min_size(mut self, width: u16, height: u16) -> Self {
        self.min_size = (width, height);
        self
    }

    /// The most room a popup over `area` takes: `popup_percent` of its width and height, centred.
    /// A caller that fits its popup to its content measures against this, then calls `size`.
    pub fn room(cx: &Context, area: Rect) -> Rect {
        let percent = u32::from(cx.theme.layout.popup_percent.clamp(10, 100));
        let width = (u32::from(area.width) * percent / 100) as u16;
        let height = (u32::from(area.height) * percent / 100) as u16;
        centered(area, width, height)
    }

    /// The popup's rectangle in `area`.
    pub fn rect(&self, cx: &Context, area: Rect) -> Rect {
        match self.size {
            Some((width, height)) => centered(area, width, height),
            None => Self::room(cx, area),
        }
    }

    /// Draws the popup over `area` and returns its content rectangle, inside the border and
    /// padding; `None` (nothing drawn) when the popup would be smaller than `min_size`.
    pub fn draw(self, cx: &Context, area: Rect, buf: &mut Buffer) -> Option<Rect> {
        let rect = self.rect(cx, area);
        if rect.width < self.min_size.0 || rect.height < self.min_size.1 {
            return None;
        }
        cx.motion.overlay(buf, area);
        crate::dim::dim(buf, area, cx);
        Clear.render(rect, buf);
        Some(Pane::new().title(self.title).focused(true).draw(cx, rect, buf))
    }
}

/// A `width` by `height` rectangle in the middle of `area`, cut to the area.
fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests;
