//! The look of a highlighted row: the bar behind the hovered row, a tinted row or a plain one.

use crate::theme::{Theme, mix};
use ratatui::style::{Color, Modifier, Style};

/// The style of a row's bar: a faded blue (the accent) for the hovered row, a faded
/// tint of `tint` (a git color, say) for a row that has one, nothing otherwise.
pub fn bar(theme: &Theme, hovered: bool, tint: Option<Color>) -> Style {
    let c = &theme.colors;
    match (hovered, tint) {
        (true, _) => {
            Style::new().bg(mix(c.accent.into(), c.bg.into(), 28)).add_modifier(Modifier::BOLD)
        }
        (false, Some(t)) => Style::new().bg(mix(t, c.bg.into(), 14)),
        (false, None) => Style::new(),
    }
}

#[cfg(test)]
mod tests;
