//! Tests for the chooser popup.

use super::*;
use crate::Theme;

/// A key press without modifiers.
fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// A chooser over three rows.
fn three() -> Choose {
    Choose::new("open with", vec!["editor".into(), "system opener".into(), "other".into()])
}

#[test]
fn the_cursor_moves_and_enter_picks_the_row_under_it() {
    let mut choose = three();
    assert_eq!(choose.key(&press(KeyCode::Down)), Choice::Open);
    assert_eq!(choose.key(&press(KeyCode::Down)), Choice::Open);
    assert_eq!(choose.key(&press(KeyCode::Down)), Choice::Open);
    assert_eq!(choose.key(&press(KeyCode::Enter)), Choice::Picked(2));
    assert_eq!(choose.key(&press(KeyCode::Up)), Choice::Open);
    assert_eq!(choose.key(&press(KeyCode::Enter)), Choice::Picked(1));
}

#[test]
fn a_digit_picks_that_row_and_one_past_the_end_does_nothing() {
    let mut choose = three();
    assert_eq!(choose.key(&press(KeyCode::Char('2'))), Choice::Picked(1));
    assert_eq!(choose.key(&press(KeyCode::Char('4'))), Choice::Open);
}

#[test]
fn escape_cancels() {
    assert_eq!(three().key(&press(KeyCode::Esc)), Choice::Cancel);
}

#[test]
fn the_popup_shows_the_title_and_every_row() {
    let theme = Theme::default();
    let cx = Context::still(&theme);
    let area = Rect::new(0, 0, 60, 20);
    let mut buf = Buffer::empty(area);
    three().render(area, &mut buf, &cx);

    let flat: String = (0..area.height)
        .flat_map(|y| (0..area.width).map(move |x| (x, y)))
        .map(|(x, y)| buf[(x, y)].symbol().to_string())
        .collect();
    for text in ["open with", "editor", "system opener", "other"] {
        assert!(flat.contains(text), "{text} in {flat}");
    }
}
