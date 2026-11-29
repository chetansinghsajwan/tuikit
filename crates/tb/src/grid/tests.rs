//! Tests for the grid editor.

use super::*;
use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

/// A grid with the runner's dispatcher in front of it, so keys reach it the way they do in the
/// app.
struct Rig {
    grid: Grid,
    dispatcher: ui::app::Dispatcher,
}

impl Rig {
    /// Puts `grid` behind a dispatcher built the way `tb` builds its app.
    fn new(mut grid: Grid) -> Rig {
        let dispatcher = ui::app::AppRunner::new("tb")
            .commands(crate::keys::commands())
            .groups(crate::keys::GROUPS)
            .dispatcher(&mut grid);
        Rig { grid, dispatcher }
    }

    /// Sends one event through the dispatcher.
    fn handle_event(&mut self, ev: &Event) -> Request {
        self.dispatcher.handle_event(&mut self.grid, ev, &mut ui::app::NoHost)
    }
}

impl std::ops::Deref for Rig {
    type Target = Grid;

    fn deref(&self) -> &Grid {
        &self.grid
    }
}

/// Builds an editor over comma-separated `text`, with no file.
fn grid(text: &str) -> Rig {
    Rig::new(Grid::new(Table::parse(text, ','), None))
}

/// Sends the characters of `keys` as key presses and returns the last request.
fn press(g: &mut Rig, keys: &str) -> Request {
    let mut last = Request::None;
    for ch in keys.chars() {
        last = g.handle_event(&Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)));
    }
    last
}

/// Presses Enter.
fn enter(g: &mut Rig) {
    g.handle_event(&Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
}

#[test]
fn move_edit_undo_and_redo() {
    let mut g = grid("a,b\n1,2\n");
    press(&mut g, "jl");
    assert_eq!(g.cursor(), (1, 1));
    press(&mut g, "e");
    assert!(g.is_typing());
    press(&mut g, "0");
    enter(&mut g);
    assert_eq!(g.table().value(1, 1), "20");
    assert!(g.modified());
    press(&mut g, "u");
    assert_eq!(g.table().value(1, 1), "2");
    assert!(!g.modified());
    g.handle_event(&Event::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)));
    assert_eq!(g.table().value(1, 1), "20");
}

#[test]
fn rows_and_columns_are_added_moved_and_deleted_with_confirmation() {
    let mut g = grid("a,b\n1,2\n3,4\n");
    press(&mut g, "j");
    press(&mut g, "d");
    assert_eq!(g.table().row_count(), 3, "asks first");
    press(&mut g, "d");
    assert_eq!(g.table().to_text(), "a,b\n3,4\n");
    press(&mut g, "a");
    assert_eq!(g.cursor(), (2, 0));
    press(&mut g, "L");
    assert_eq!(g.cursor(), (2, 1));
    assert_eq!(g.table().to_text(), "b,a\n4,3\n,\n");
}

#[test]
fn sort_keeps_the_header_and_find_jumps_between_cells() {
    let mut g = grid("n,s\n10,b\n9,a\n");
    press(&mut g, "s");
    assert_eq!(g.table().to_text(), "n,s\n9,a\n10,b\n");
    press(&mut g, "/");
    press(&mut g, "b");
    enter(&mut g);
    assert_eq!(g.cursor(), (2, 1));
}

#[test]
fn quit_asks_when_modified_and_save_writes_the_file() {
    let dir = std::env::temp_dir().join(format!("tb-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.csv");
    std::fs::write(&path, "a,b\n1,2\n").unwrap();
    let mut g = Rig::new(Grid::open(&path).unwrap());
    press(&mut g, "x");
    assert_eq!(press(&mut g, "q"), Request::None, "asks about the unsaved change");
    assert_eq!(press(&mut g, "q"), Request::Quit);
    let mut g = Rig::new(Grid::open(&path).unwrap());
    press(&mut g, "x");
    g.handle_event(&Event::Key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), ",b\n1,2\n");
    assert!(!g.modified());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn numbers_sit_right_and_the_header_stays_on_top_while_scrolling() {
    let text: String = std::iter::once("name,qty\n".to_string())
        .chain((0..30).map(|i| format!("item{i},{i}\n")))
        .collect();
    let mut g = grid(&text);
    press(&mut g, "G");
    let theme = ui::Theme::load();
    let area = Rect::new(0, 0, 30, 8);
    let mut buf = Buffer::empty(area);
    g.grid.render(area, &mut buf, &ui::Context::new(&theme), true);
    let lines: Vec<String> =
        (0..8).map(|y| (0..30).map(|x| buf[(x, y)].symbol().to_string()).collect()).collect();
    assert!(lines[1].contains("name") && lines[1].contains("qty"), "{lines:#?}");
    assert!(lines.iter().any(|l| l.contains("item29 │  29")), "{lines:#?}");
}

#[test]
fn it_draws_the_header_the_cursor_and_the_footer() {
    let mut g = grid("name,qty\nfig,3\nplum,12\n");
    let theme = ui::Theme::load();
    let area = Rect::new(0, 0, 40, 8);
    let mut buf = Buffer::empty(area);
    g.grid.render(area, &mut buf, &ui::Context::new(&theme), true);
    let text: String = (0..8)
        .map(|y| (0..40).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>() + "\n")
        .collect();
    assert!(
        text.contains("name") && text.contains("plum") && text.contains("3 rows × 2 cols"),
        "{text}"
    );
}
