//! Tests for the help popup.

use super::*;
use crate::Theme;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// A plain key press of the character `c`.
fn k(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}

/// Three commands as the help lists them.
fn rows() -> Vec<Row> {
    let row = |id, name: &'static str, keys: &str, desc: &'static str| Row {
        id,
        name: name.into(),
        keys: keys.to_string(),
        desc: desc.into(),
        basic: false,
    };
    vec![
        row("view.columns", "columns", "space v c", "cycle the columns"),
        row("view.show_hidden", "hidden", ". / space v h", "toggle hidden files"),
        row("page.down", "page down", "ctrl-d", "half a page"),
    ]
}

/// What `help` draws over an 80 by 24 area, as text.
fn drawn(help: &mut Help, rows: &[Row]) -> String {
    let area = Rect::new(0, 0, 80, 24);
    let mut buf = Buffer::empty(area);
    help.render(area, &mut buf, &Context::new(&Theme::default()), "Keys", rows);
    (0..24)
        .map(|y| (0..80).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>() + "\n")
        .collect()
}

#[test]
fn the_help_lists_every_command_with_its_keys() {
    let rows = rows();
    let mut help = Help::default();
    let text = drawn(&mut help, &rows);
    assert!(
        text.contains("Keys") && text.contains("space v c") && text.contains("toggle hidden files"),
        "{text}"
    );
    let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
    assert!(help.key(&k('j')) && !help.key(&esc));
}

#[test]
fn help_search_filters_rows_and_esc_clears_before_closing() {
    let rows = rows();
    let mut help = Help::default();
    assert!(drawn(&mut help, &rows).contains("/ to search"));
    help.key(&k('/'));
    for c in "hidden".chars() {
        help.key(&k(c));
    }
    let t = drawn(&mut help, &rows);
    assert!(
        t.contains("/ hidden") && t.contains("toggle hidden files") && !t.contains("half a page"),
        "{t}"
    );
    // Enter keeps the filter, Esc clears it, a second Esc closes.
    help.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(drawn(&mut help, &rows).contains("/ hidden"));
    let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
    assert!(help.key(&esc));
    assert!(drawn(&mut help, &rows).contains("half a page"));
    assert!(!help.key(&esc));
    // Nothing matches: say so.
    let mut help = Help::default();
    help.key(&k('/'));
    help.key(&k('z'));
    help.key(&k('z'));
    help.key(&k('z'));
    assert!(drawn(&mut help, &rows).contains("no match"));
}
