//! Tests for the app runner.

use super::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ui::keys::{Command, DefaultBinding};

/// The tool's own command in the tests.
const OWN: &[Command] =
    &[Command { id: "thing.do", name: "do", desc: "do the thing", basic: false }];
/// The default keys of [`OWN`].
const OWN_KEYS: &[DefaultBinding] = &[DefaultBinding { id: "thing.do", keys: &["t"] }];

/// An app with a cursor over ten rows, that can pretend to be typing.
#[derive(Default)]
struct Fake {
    cursor: isize,
    typing: bool,
    ran: Vec<&'static str>,
    presses: usize,
    tab: usize,
    tabs: bool,
    dynamic: bool,
    opened: usize,
    got: Vec<char>,
    unbound: Vec<String>,
    no_nav: bool,
    ctx: usize,
    scroll: Option<PreviewScroll>,
    /// The commands the app declares, when the test wants others than `OWN`.
    commands: Option<Commands>,
    contexts: Vec<Commands>,
}

impl App for Fake {
    type Args = ();
    type Error = std::convert::Infallible;

    fn init((): ()) -> Result<Self, Self::Error> {
        Ok(Fake::default())
    }

    fn commands(&self) -> Commands {
        self.commands.clone().unwrap_or_else(|| Commands::of(OWN, OWN_KEYS))
    }

    fn contexts(&self) -> Vec<Commands> {
        self.contexts.clone()
    }

    fn render(&mut self, _: &ui::Context, _: Rect, _: &mut Buffer) {}

    fn captures_input(&self, _ev: &Event) -> bool {
        self.typing
    }

    fn on_event(&mut self, ev: &Event, _host: &mut dyn Host) -> Request {
        if let Event::Key(KeyEvent { code: KeyCode::Char(c), .. }) = ev {
            self.got.push(*c);
        }
        Request::None
    }

    fn run_command(&mut self, id: &'static str, _host: &mut dyn Host) -> Request {
        self.ran.push(id);
        Request::None
    }

    fn on_keypress(&mut self) {
        self.presses += 1;
    }

    fn on_unbound_keys(&mut self, keys: &str) {
        self.unbound.push(keys.to_string());
    }

    fn navigable(&mut self) -> Option<&mut dyn Navigable> {
        if self.no_nav { None } else { Some(self) }
    }

    fn context(&self) -> usize {
        self.ctx
    }

    fn tabbed(&mut self) -> Option<&mut dyn Tabbed> {
        if self.tabs { Some(self) } else { None }
    }

    fn preview_scroll(&mut self) -> Option<&mut PreviewScroll> {
        self.scroll.as_mut()
    }
}

impl Tabbed for Fake {
    fn tab_next(&mut self) {
        self.tab += 1;
    }

    fn tab_prev(&mut self) {
        self.tab = self.tab.saturating_sub(1);
    }

    fn tab_select(&mut self, index: usize) {
        self.tab = index;
    }

    fn can_open_close_tabs(&self) -> bool {
        self.dynamic
    }

    fn tab_open(&mut self) {
        self.opened += 1;
    }
}

impl Navigable for Fake {
    fn move_by(&mut self, delta: isize) {
        self.cursor = (self.cursor + delta).clamp(0, 9);
    }

    fn page_row_count(&self) -> usize {
        4
    }

    fn move_to_top(&mut self) {
        self.cursor = 0;
    }

    fn move_to_bottom(&mut self) {
        self.cursor = 9;
    }
}

/// Presses `key` on the app: a character, `space`, `pagedown`, or `ctrl-` and a character.
fn press(d: &mut Dispatcher, s: &mut Fake, key: &str) -> Request {
    let (code, mods) = match key {
        "space" => (KeyCode::Char(' '), KeyModifiers::NONE),
        "pagedown" => (KeyCode::PageDown, KeyModifiers::NONE),
        _ => match key.strip_prefix("ctrl-") {
            Some(c) => (KeyCode::Char(c.chars().next().unwrap()), KeyModifiers::CONTROL),
            None => (KeyCode::Char(key.chars().next().unwrap()), KeyModifiers::NONE),
        },
    };
    d.handle_event(s, &Event::Key(KeyEvent::new(code, mods)), &mut NoHost)
}

#[test]
fn nav_is_on_by_default_and_moves_the_screen() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "j");
    press(&mut d, &mut s, "j");
    assert_eq!(s.cursor, 2);
    press(&mut d, &mut s, "pagedown");
    assert_eq!(s.cursor, 6);
    press(&mut d, &mut s, "ctrl-k");
    assert_eq!(s.cursor, 1, "a step is five rows by default");
    press(&mut d, &mut s, "G");
    assert_eq!(s.cursor, 9);
    press(&mut d, &mut s, "g");
    assert_eq!(s.cursor, 0);
    assert!(s.ran.is_empty(), "the runner ran every one of these itself");
}

#[test]
fn an_app_without_movement_gets_no_nav_keys() {
    let _ = ui::config::init_default();
    let mut s = Fake { no_nav: true, ..Fake::default() };
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "j");
    assert_eq!(s.got, vec!['j'], "an unbound key goes to the app");
}

#[test]
fn ctrl_d_and_ctrl_u_are_not_movement() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "ctrl-d");
    press(&mut d, &mut s, "ctrl-u");
    assert_eq!(s.cursor, 0, "they are left to the preview scroll");
}

#[test]
fn a_screen_with_a_preview_gets_the_shared_scroll_keys_and_the_wheel() {
    let _ = ui::config::init_default();
    use ratatui::crossterm::event::{MouseEvent, MouseEventKind};
    let mut scroll = PreviewScroll::default();
    scroll.view(Rect::new(20, 0, 30, 10), 100);
    let mut s = Fake { scroll: Some(scroll), ..Fake::default() };
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "ctrl-d");
    assert_eq!(s.scroll.as_ref().unwrap().offset(), 5);
    press(&mut d, &mut s, "ctrl-u");
    assert_eq!(s.scroll.as_ref().unwrap().offset(), 0);
    let wheel = |column| {
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column,
            row: 3,
            modifiers: KeyModifiers::NONE,
        })
    };
    d.handle_event(&mut s, &wheel(25), &mut NoHost);
    assert_eq!(s.scroll.as_ref().unwrap().offset(), 3);
    d.handle_event(&mut s, &wheel(2), &mut NoHost);
    assert_eq!(s.scroll.as_ref().unwrap().offset(), 3, "over the list, not the preview");
    assert!(s.ran.is_empty(), "the shared commands never reach the tool");
}

#[test]
fn the_tools_own_commands_reach_the_screen_and_the_shell_ones_the_loop() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let mut d = Dispatcher::new(&mut s);
    assert_eq!(press(&mut d, &mut s, "t"), Request::None);
    assert_eq!(s.ran, vec!["thing.do"]);
    assert_eq!(press(&mut d, &mut s, "?"), Request::Help);
    assert_eq!(press(&mut d, &mut s, "space"), Request::None, "the leader opens the menu");
    assert!(d.leader_menu(0).is_some());
    assert_eq!(press(&mut d, &mut s, "space"), Request::Palette);
}

#[test]
fn a_screen_that_takes_text_gets_every_key_the_leader_included() {
    let _ = ui::config::init_default();
    let mut s = Fake { typing: true, ..Fake::default() };
    let mut d = Dispatcher::new(&mut s);
    for k in ["j", "space", "?"] {
        press(&mut d, &mut s, k);
    }
    assert_eq!(s.got, vec!['j', ' ', '?']);
    assert!(d.leader_menu(0).is_none());
    assert_eq!(s.cursor, 0);
}

#[test]
fn a_sequence_nothing_is_bound_to_is_reported_to_the_screen() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "space");
    press(&mut d, &mut s, "z");
    assert_eq!(s.unbound.len(), 1);
}

#[test]
fn the_help_lists_the_shared_and_the_own_commands() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let d = Dispatcher::new(&mut s);
    let rows = d.palette_rows(0);
    let text = format!("{rows:?}");
    for want in ["up", "page down", "commands", "keys", "do"] {
        assert!(text.contains(want), "{want} is missing from the help");
    }
}

/// An id used twice is reported by `Commands::problems`, which the dispatcher turns into a panic at
/// startup. The test reads the report and does not panic: a panic that unwinds through the runner's
/// frames aborts the test process on macOS ("failed to initiate panic").
#[test]
fn a_command_id_registered_twice_is_reported() {
    const CLASH: &[Command] = &[Command { id: "nav.up", name: "up", desc: "again", basic: false }];
    const KEYS: &[DefaultBinding] = &[DefaultBinding { id: "nav.up", keys: &["x"] }];
    let mut set = Commands::of(CLASH, KEYS);
    assert!(set.problems().is_empty());
    set.add(CLASH, &[]);
    assert_eq!(set.problems(), ["duplicate command nav.up"]);
}

#[test]
fn each_context_has_its_own_keymap() {
    let _ = ui::config::init_default();
    const ONE: &[Command] =
        &[Command { id: "one.do", name: "one", desc: "in the first", basic: false }];
    const ONE_KEYS: &[DefaultBinding] = &[DefaultBinding { id: "one.do", keys: &["x"] }];
    const TWO: &[Command] =
        &[Command { id: "two.do", name: "two", desc: "in the second", basic: false }];
    const TWO_KEYS: &[DefaultBinding] = &[DefaultBinding { id: "two.do", keys: &["x"] }];
    let mut s = Fake {
        contexts: vec![Commands::of(ONE, ONE_KEYS), Commands::of(TWO, TWO_KEYS)],
        ..Fake::default()
    };
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "x");
    s.ctx = 1;
    press(&mut d, &mut s, "x");
    assert_eq!(s.ran, vec!["one.do", "two.do"]);
    let ids = |rows: Vec<Row>| rows.iter().map(|r| r.id).collect::<Vec<_>>();
    assert!(
        ids(d.palette_rows(0)).contains(&"one.do") && !ids(d.palette_rows(0)).contains(&"two.do")
    );
    assert!(
        ids(d.palette_rows(1)).contains(&"two.do") && !ids(d.palette_rows(1)).contains(&"one.do")
    );
}

#[test]
fn the_screen_hears_of_each_key_the_keymap_decides_on_but_not_captured_ones() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "j");
    press(&mut d, &mut s, "?");
    assert_eq!(s.presses, 2);
    s.typing = true;
    press(&mut d, &mut s, "j");
    assert_eq!(s.presses, 2);
}

#[test]
fn tabs_get_the_shared_keys_and_the_number_keys() {
    let _ = ui::config::init_default();
    let mut s = Fake { tabs: true, ..Fake::default() };
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "]");
    press(&mut d, &mut s, "]");
    assert_eq!(s.tab, 2);
    press(&mut d, &mut s, "[");
    assert_eq!(s.tab, 1);
    press(&mut d, &mut s, "4");
    assert_eq!(s.tab, 3, "an unbound number key goes to that tab");
    assert!(s.got.is_empty(), "the app never saw it");
    let ids: Vec<_> = d.palette_rows(0).iter().map(|r| r.id).collect();
    assert!(!ids.contains(&"tab.new"), "fixed tabs cannot be opened: {ids:?}");
}

#[test]
fn dynamic_tabs_can_be_opened_and_a_bound_number_key_stays_the_screens() {
    let _ = ui::config::init_default();
    const ONE: &[Command] =
        &[Command { id: "focus.one", name: "one", desc: "focus one", basic: false }];
    const KEYS: &[DefaultBinding] = &[DefaultBinding { id: "focus.one", keys: &["1"] }];
    let mut s = Fake {
        tabs: true,
        dynamic: true,
        commands: Some(Commands::of(ONE, KEYS)),
        ..Fake::default()
    };
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "space");
    press(&mut d, &mut s, "t");
    press(&mut d, &mut s, "n");
    assert_eq!(s.opened, 1);
    press(&mut d, &mut s, "1");
    assert_eq!((s.tab, s.ran.as_slice()), (0, &["focus.one"][..]), "the bound key wins");
}

#[test]
fn an_app_without_tabs_gets_no_tab_keys() {
    let _ = ui::config::init_default();
    let mut s = Fake::default();
    let mut d = Dispatcher::new(&mut s);
    press(&mut d, &mut s, "]");
    assert_eq!(s.got, vec![']']);
}

#[test]
fn every_app_gets_the_log_commands_under_leader_capital_l() {
    let _ = ui::config::init_default();
    let mut app = Fake::default();
    let d = Dispatcher::new(&mut app);
    let rows = d.palette_rows(0);

    for id in ["log.open", "log.level"] {
        assert!(rows.iter().any(|r| r.id == id), "{id} is in the palette");
    }
    let open = rows.iter().find(|r| r.id == "log.open").unwrap();
    assert!(open.keys.contains(" L o"), "{}", open.keys);
}

#[test]
fn opening_a_log_that_was_never_started_says_so_and_the_message_goes_away() {
    let _ = ui::config::init_default();
    let mut app = Fake::default();
    let mut d = Dispatcher::new(&mut app);

    assert_eq!(d.run_command(&mut app, "log.open", &mut NoHost), Request::None);
    let notice = d.notice().expect("the command says what happened");
    assert!(notice.is_error && notice.text.contains("no log"), "{}", notice.text);

    assert!(!d.clear_old_notice(), "a new message stays");
}
