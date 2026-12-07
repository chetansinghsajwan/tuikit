//! `Component` and `Context`: the one shape every drawn part of a tool takes, and the context it draws in.
//!
//! A component is built from its content (its props) and drawn once, by value, like a ratatui
//! `Widget`. What every component needs and no caller should pass by hand, the theme and the motion
//! memory, comes from the `Context` instead, so it is not threaded through each call and a test builds its
//! own `Context` with a fresh `Motion` instead of sharing the process-wide one.

/// The popup to pick one thing from a short list.
pub mod choose;

/// The popup with a few labelled fields.
pub mod form;

/// The footer line.
pub mod footer;

/// Graphs and meters.
pub mod graph;

/// The help of the keys.
pub mod help;

/// The which-key menu.
pub mod menu;

/// The popup to choose several things at once.
pub mod multi;

/// The bordered pane with a title.
pub mod pane;

/// The popup over a screen.
pub mod popup;

/// The one-line prompt and its suggestions.
pub mod prompt;

/// The tab strip, with its model.
pub mod tabs;

/// The table every list is drawn with.
pub mod table;

/// The rows of a tree.
pub mod tree;

use crate::anim::{self, Motion};
use crate::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// What a component draws with: the theme, and the motion memory it reports what it drew to.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub theme: &'a Theme,
    pub motion: &'a Motion,
}

impl<'a> Context<'a> {
    /// A context on `theme` with the process-wide motion, the one the runner finishes each frame.
    pub fn new(theme: &'a Theme) -> Context<'a> {
        Context { theme, motion: anim::default_motion() }
    }

    /// A context on `theme` that draws without motion, for a host that draws tuikit parts in its own
    /// frames and never finishes a motion (an editor): nothing is noted between frames.
    pub fn still(theme: &'a Theme) -> Context<'a> {
        Context { theme, motion: anim::still_motion() }
    }

    /// A context on `theme` with its own `motion`, for tests and for drawing off screen.
    pub fn with_motion(theme: &'a Theme, motion: &'a Motion) -> Context<'a> {
        Context { theme, motion }
    }
}

/// A drawn part of a screen: built from its content, then drawn into `area` with `cx`.
pub trait Component {
    fn render(self, cx: &Context, area: Rect, buf: &mut Buffer);
}

#[cfg(test)]
mod tests;
