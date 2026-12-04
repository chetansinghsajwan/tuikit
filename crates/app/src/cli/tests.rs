//! Tests for the clap styles.

use super::*;

#[test]
fn an_rgb_theme_color_becomes_a_foreground_color() {
    let style = paint(ThemeColor::Rgb(1, 2, 3));
    assert_eq!(style.get_fg_color(), Some(Color::Rgb(RgbColor(1, 2, 3))));
}

#[test]
fn a_color_that_is_not_rgb_keeps_the_terminal_color() {
    assert_eq!(paint(ThemeColor::Red).get_fg_color(), None);
}

#[test]
fn the_section_names_are_bold() {
    assert!(styles().get_header().get_effects().contains(clap::builder::styling::Effects::BOLD));
}
