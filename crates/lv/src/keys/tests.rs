//! Tests for the key table.

use super::*;
use app::{NAV_BINDINGS, NAV_COMMANDS};

#[test]
fn every_command_is_described_and_every_key_parses_and_is_used_once() {
    // The shared movement is registered by the app runner before the viewer's own table.
    let mut all = keymap::Commands::of(NAV_COMMANDS, NAV_BINDINGS);
    all.extend(&commands());
    assert_eq!(all.problems(), Vec::<String>::new());
}

/// A keymap of the shared movement and the viewer's commands, as the app runner builds it.
fn keymap() -> keymap::Keymap {
    let _ = config::init_default();
    let mut all = keymap::Commands::of(NAV_COMMANDS, NAV_BINDINGS);
    all.extend(&commands());
    keymap::Keymap::new("space", &all, GROUPS)
}

/// A plain key press of `c`.
fn press(c: char) -> ratatui::crossterm::event::KeyEvent {
    ratatui::crossterm::event::KeyEvent::new(
        ratatui::crossterm::event::KeyCode::Char(c),
        ratatui::crossterm::event::KeyModifiers::NONE,
    )
}

#[test]
fn l_and_g_open_menus_that_name_what_follows() {
    let mut keys = keymap();
    assert_eq!(keys.feed(&press('g')), keymap::Feed::Pending);
    let menu = keys.menu().expect("a menu is open");
    assert_eq!(menu.title, "go to");
    let shown: Vec<&str> = menu.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(shown, vec!["e", "g", "n", "t"]);
    assert_eq!(keys.feed(&press('g')), keymap::Feed::Run("nav.top"));

    assert_eq!(keys.feed(&press('l')), keymap::Feed::Pending);
    assert_eq!(keys.menu().expect("a menu is open").title, "level");
    assert_eq!(keys.feed(&press('w')), keymap::Feed::Run("level.warn"));
    assert_eq!(keys.feed(&press('G')), keymap::Feed::Run("nav.bottom"));
}
