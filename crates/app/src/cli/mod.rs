//! The colors of the help and the errors that clap prints, taken from the theme, so the
//! command line looks like the tools: section names in the accent, flags and commands in the
//! info color, placeholders muted. Clap turns the colors off by itself when the output is not a
//! terminal, when `NO_COLOR` is set or with `--color never`.
//!
//! A tool uses it with `#[command(styles = app::cli::styles())]`.

use clap::builder::styling::{Color, RgbColor, Style, Styles};
use ratatui::style::Color as ThemeColor;
use ui::Theme;

/// The clap styles for the user's theme.
pub fn styles() -> Styles {
    let colors = Theme::load().colors;
    let bold = |color: ThemeColor| paint(color).bold();

    Styles::styled()
        .header(bold(colors.accent.into()))
        .usage(bold(colors.accent.into()))
        .literal(paint(colors.info.into()))
        .placeholder(paint(colors.muted.into()))
        .error(bold(colors.error.into()))
        .valid(paint(colors.success.into()))
        .invalid(paint(colors.warning.into()))
}

/// A style that only sets the foreground; a theme color that is not RGB leaves the terminal's
/// own color.
fn paint(color: ThemeColor) -> Style {
    match color {
        ThemeColor::Rgb(r, g, b) => Style::new().fg_color(Some(Color::Rgb(RgbColor(r, g, b)))),
        _ => Style::new(),
    }
}

#[cfg(test)]
mod tests;
