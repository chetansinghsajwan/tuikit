//! Tests for the form popup.

use super::*;
use crate::Theme;
use ratatui::crossterm::event::KeyEvent;

/// A key press without modifiers.
fn press(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

/// Types `text` into the focused field.
fn type_text(form: &mut Form, text: &str) {
    for ch in text.chars() {
        form.key(&press(KeyCode::Char(ch)));
    }
}

/// A merge form: the source filled in, the target empty, both suggesting branch names.
fn merge() -> Form {
    let names = vec!["main".to_string(), "feature".to_string(), "fix".to_string()];
    Form::new("merge", &[("from", "feature"), ("into", "")])
        .suggest(0, names.clone())
        .suggest(1, names)
}

#[test]
fn the_focus_starts_on_the_first_empty_field() {
    let mut form = merge();
    type_text(&mut form, "main");
    assert_eq!(form.values(), ["feature", "main"]);
}

#[test]
fn tab_fills_in_the_chosen_suggestion_and_moves_on() {
    let mut form = merge();
    type_text(&mut form, "fi");
    form.key(&press(KeyCode::Down));
    form.key(&press(KeyCode::Tab));
    assert_eq!(form.values(), ["feature", "fix"]);
}

#[test]
fn back_tab_moves_to_the_field_before() {
    let mut form = merge();
    form.key(&press(KeyCode::BackTab));
    form.key(&press(KeyCode::End));
    type_text(&mut form, "2");
    assert_eq!(form.values(), ["feature2", ""]);
}

#[test]
fn up_and_down_move_between_fields_that_suggest_nothing() {
    let mut form = Form::new("rename", &[("old", "a"), ("new", "b")]);
    assert_eq!(form.focus, 0);
    form.key(&press(KeyCode::Down));
    assert_eq!(form.focus, 1);
    form.key(&press(KeyCode::Up));
    assert_eq!(form.focus, 0);
}

#[test]
fn enter_submits_and_escape_cancels() {
    assert_eq!(merge().key(&press(KeyCode::Enter)), Answer::Submit);
    assert_eq!(merge().key(&press(KeyCode::Esc)), Answer::Cancel);
    assert_eq!(merge().key(&press(KeyCode::Char('x'))), Answer::Open);
}

#[test]
fn the_popup_shows_the_title_the_labels_the_values_and_the_suggestions() {
    let theme = Theme::default();
    let cx = Context::still(&theme);
    let area = Rect::new(0, 0, 70, 24);
    let mut buf = Buffer::empty(area);
    merge().render(area, &mut buf, &cx);

    let flat: String = (0..area.height)
        .flat_map(|y| (0..area.width).map(move |x| (x, y)))
        .map(|(x, y)| buf[(x, y)].symbol().to_string())
        .collect();
    for text in ["merge", "from", "into", "feature", "main", "fix"] {
        assert!(flat.contains(text), "{text} in {flat}");
    }
}
