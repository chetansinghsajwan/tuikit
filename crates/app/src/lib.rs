//! The app runner: the terminal, the keymap, the event loop and the overlays every full-screen
//! tool shares (leader menu, keys help, command palette). A tool implements `App`, which also
//! declares its own commands, groups and tick, and starts with `main`, so none of them writes its
//! own setup, loop, help, suspend logic or exit handling. The runner registers the shared commands
//! itself (movement, palette, help), so the help and the palette look the same everywhere.

use keymap::{Commands, Feed, Group, Keymap, Menu, Row};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
    MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::layout::Rect;
use std::fs::{File, OpenOptions};
use std::io;
use std::time::{Duration, Instant};
use ui::Theme;
use ui::components::footer::{Footer, Notice};
use ui::components::help::Help;
use ui::components::menu::render as render_menu;
use ui::components::{Component, Context};

pub use ui::core::{
    NAV_BINDINGS, NAV_COMMANDS, Navigable, PREVIEW_BINDINGS, PREVIEW_COMMANDS, PreviewScroll,
    run_nav,
};

/// The terminal the tools draw on, backed by `/dev/tty` so stdout stays free for the caller.
pub type Term = Terminal<CrosstermBackend<File>>;

/// What an app asks the runner to do after it handled an event or ran a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    None,

    /// Leave the loop.
    Quit,

    /// Open the keys help.
    Help,

    /// Open the command palette.
    Palette,
}

/// The terminal as an app may use it while it handles an event: to hand the terminal to an
/// editor or to open the picker over the app. Kept apart from `Term` so tests need no terminal.
pub trait Host {
    /// Gives the terminal up while `f` runs (an editor, a pager) and takes it back.
    fn suspend(&mut self, f: &mut dyn FnMut()) -> io::Result<()>;

    /// Runs `f`, which opens the picker: inside zellij that is a floating pane over the app, so
    /// the app stays; elsewhere the picker takes the terminal, so it is given up first.
    fn overlay(&mut self, f: &mut dyn FnMut()) -> io::Result<()>;
}

/// Gives the terminal to `f` and takes it back afterwards.
pub fn with_suspended<T>(host: &mut dyn Host, f: impl FnOnce() -> T) -> io::Result<T> {
    let mut f = Some(f);
    let mut out = None;
    host.suspend(&mut || out = f.take().map(|f| f()))?;
    Ok(out.expect("the host runs the closure"))
}

/// Runs `f`, which opens the picker, over the app where the terminal allows it.
pub fn with_overlay<T>(host: &mut dyn Host, f: impl FnOnce() -> T) -> io::Result<T> {
    let mut f = Some(f);
    let mut out = None;
    host.overlay(&mut || out = f.take().map(|f| f()))?;
    Ok(out.expect("the host runs the closure"))
}

impl Host for Term {
    fn suspend(&mut self, f: &mut dyn FnMut()) -> io::Result<()> {
        leave(self)?;
        f();
        enter(self)
    }

    fn overlay(&mut self, f: &mut dyn FnMut()) -> io::Result<()> {
        if floating::wanted(false) {
            f();
            Ok(())
        } else {
            self.suspend(f)
        }
    }
}

/// A host with no terminal behind it: the closures just run. For tests.
pub struct NoHost;

impl Host for NoHost {
    fn suspend(&mut self, f: &mut dyn FnMut()) -> io::Result<()> {
        f();
        Ok(())
    }

    fn overlay(&mut self, f: &mut dyn FnMut()) -> io::Result<()> {
        f();
        Ok(())
    }
}

/// Tabs of an app. An app that offers them gets the shared `tab.*` commands (and their keys)
/// without declaring them, and the number keys `1` to `9` go to a tab when nothing else is bound
/// to them.
pub trait Tabbed {
    /// Switches to the next tab, wrapping around.
    fn tab_next(&mut self);

    /// Switches to the previous tab, wrapping around.
    fn tab_prev(&mut self);

    /// Switches to the tab at `index` (0 for the first); out of range does nothing.
    fn tab_select(&mut self, index: usize);

    /// Whether the user opens and closes tabs (a file explorer) or the tabs are fixed (the Status,
    /// Commits and Refs tabs of a git screen). Only dynamic tabs get the commands below.
    fn can_open_close_tabs(&self) -> bool {
        false
    }

    /// Opens a new tab where this one is.
    fn tab_open(&mut self) {}

    /// Brings back the tab closed last.
    fn tab_reopen(&mut self) {}

    /// Opens a copy of this tab next to it.
    fn tab_duplicate(&mut self) {}

    /// Moves this tab by `delta` places.
    fn tab_move(&mut self, _delta: isize) {}

    /// Closes this tab.
    fn tab_close(&mut self) {}
}

/// A tool's app: how it draws, how it runs its own commands, and what it declares about itself
/// (its commands, groups, leader key and tick). The runner owns the keymap, so it decides which key
/// means which command.
pub trait App: Sized {
    /// What the app starts from: the parsed command line, or whatever its tool hands over.
    type Args;

    /// Why the app could not start; printed as `tool: error` before the process exits with 2.
    type Error: std::fmt::Display;

    /// Builds the app from `args`: open the files, check the repository, set the state up. It runs
    /// before the terminal is touched, so an error prints normally.
    fn init(args: Self::Args) -> Result<Self, Self::Error>;

    /// The tool's own commands and their default keys.
    fn commands(&self) -> Commands {
        Commands::default()
    }

    /// Extra commands that apply only while a context is active (a focused pane), one set each;
    /// `App::context` picks the set. Each context gets its own keymap, so the same key may mean
    /// different things in different contexts.
    fn contexts(&self) -> Vec<Commands> {
        Vec::new()
    }

    /// Names for the tool's leader-menu prefixes.
    fn groups(&self) -> &'static [Group] {
        &[]
    }

    /// The key that starts the leader menu, unless the user's configuration sets another.
    fn leader(&self) -> &'static str {
        "space"
    }

    /// How long the loop waits for input before it calls `App::on_tick`.
    fn tick_interval(&self) -> Duration {
        Duration::from_millis(250)
    }

    /// Called once the loop has ended and the terminal is back: print the result, write files and
    /// return the exit code of the process. It takes the app, so it can hand over what the app
    /// holds.
    fn finish(self) -> io::Result<u8> {
        Ok(0)
    }

    /// Draws the whole app with `cx`.
    fn render(&mut self, cx: &Context, area: Rect, buf: &mut Buffer);

    /// Whether this event is the app's own and the keymap, leader included, stays out of it:
    /// typed text in a prompt, an answer to a question.
    fn captures_input(&self, _ev: &Event) -> bool {
        false
    }

    /// Reacts to an event the keymap did not turn into a command: events `captures` claimed,
    /// keys nothing is bound to, and every other event.
    fn on_event(&mut self, _ev: &Event, _host: &mut dyn Host) -> Request {
        Request::None
    }

    /// Runs one of the tool's own commands by id (also what a palette pick resolves to).
    fn run_command(&mut self, id: &'static str, host: &mut dyn Host) -> Request;

    /// Called for each key press the keymap is about to decide on (not for keys the app
    /// captures): a place to clear a message left by the last command.
    fn on_keypress(&mut self) {}

    /// A key sequence ended on a key nothing is bound to; `keys` names the sequence.
    fn on_unbound_keys(&mut self, _keys: &str) {}

    /// Called when no input came for a tick: background work and clocks go here. Returns whether
    /// the app changed and must be drawn again.
    fn on_tick(&mut self) -> bool {
        false
    }

    /// The movement the app offers, if any.
    fn navigable(&mut self) -> Option<&mut dyn Navigable> {
        None
    }

    /// The scroll state of the app's preview pane, if it has one. The runner then runs the shared
    /// `preview.*` commands on it and scrolls it with the mouse wheel over the pane.
    fn preview_scroll(&mut self) -> Option<&mut PreviewScroll> {
        None
    }

    /// The tabs the app offers, if any.
    fn tabbed(&mut self) -> Option<&mut dyn Tabbed> {
        None
    }

    /// Which set of `App::contexts` is active (the focused pane): its commands and keys apply now.
    fn context(&self) -> usize {
        0
    }
}

/// The default keys of the runner's own commands.
mod binds;

/// The colors of the help and the errors clap prints.
pub mod cli;

/// The runner's own commands.
mod commands;

/// The exit codes of the tools.
pub mod exit;

/// A tool that shows a picker or a panel in a floating pane of zellij.
pub mod floating;

/// The shared commands on the log.
mod logs;

/// The command palette, with the history of the commands run from it.
pub mod palette;

use commands::{DYNAMIC_TABS, LOG_GROUP, LOGS, RUNNER, TAB_GROUP, TABS};
use palette::choose;

/// Starts the app `A` from `args` and turns the outcome into the exit code of the process: the
/// whole of a tool's `main`. It loads the shared config of `tool` (printing what is wrong with
/// it), calls `App::init`, runs the app until it quits, and returns what `App::finish` says. A
/// failure at any step is printed as `tool: message` and exits with 2.
///
/// # Example
///
/// A tool is an `App` and a `main` that hands it to this function. This one draws nothing and
/// quits on its first command:
///
/// ```no_run
/// use app::{App, Host, Request};
/// use ratatui::buffer::Buffer;
/// use ratatui::layout::Rect;
/// use ui::Context;
///
/// struct Hello;
///
/// impl App for Hello {
///     type Args = ();
///     type Error = std::convert::Infallible;
///
///     fn init(_args: ()) -> Result<Self, Self::Error> {
///         Ok(Hello)
///     }
///
///     fn render(&mut self, _cx: &Context, _area: Rect, _buf: &mut Buffer) {}
///
///     fn run_command(&mut self, _id: &'static str, _host: &mut dyn Host) -> Request {
///         Request::Quit
///     }
/// }
///
/// fn main() -> std::process::ExitCode {
///     app::main::<Hello>("hello", ())
/// }
/// ```
pub fn main<A: App>(tool: &'static str, args: A::Args) -> std::process::ExitCode {
    let problems = config::init(tool);
    for problem in &problems {
        eprintln!("{tool}: {problem}");
    }
    logs::init(tool);
    log::info!("{tool} starts");
    for problem in &problems {
        log::warn!("config: {problem}");
    }
    let outcome = A::init(args)
        .map_err(|e| e.to_string())
        .and_then(|mut app| run(tool, &mut app).map(|()| app).map_err(|e| e.to_string()))
        .and_then(|app| app.finish().map_err(|e| e.to_string()));
    match outcome {
        Ok(code) => std::process::ExitCode::from(code),
        Err(e) => {
            log::error!("{tool} failed: {e}");
            eprintln!("{tool}: {e}");
            exit::Exit::Failed.into()
        }
    }
}

/// Runs `app` on the terminal until it quits and always restores the terminal afterwards. `main`
/// calls it; call it yourself only to run another app after the first (to show a list again after
/// an entry was deleted, say).
pub fn run<A: App>(tool: &'static str, app: &mut A) -> io::Result<()> {
    let mut dispatcher = Dispatcher::new(app);
    let mut term = open()?;
    enter(&mut term)?;
    let result = event_loop(tool, &mut dispatcher, &mut term, app);
    let _ = leave(&mut term);
    result
}

/// Turns events into commands: the keymap decides, the runner runs the shared commands and the
/// app the rest.
pub struct Dispatcher {
    /// One per context, the first alone when the tool has none.
    keymaps: Vec<Keymap>,
    nav: bool,
    tabs: bool,
    preview: bool,

    /// What the last shared command says, shown over the foot of the screen for a moment.
    notice: Option<(Notice, Instant)>,
}

/// How long the message of a shared command stays on the screen.
const NOTICE_TIME: Duration = Duration::from_millis(2500);

impl Dispatcher {
    /// Builds the keymaps (one per context) from the shared commands, the app's own and the user's
    /// configuration. Panics when two commands of a keymap share an id, so a clash shows up at
    /// startup, not as a dead key.
    pub fn new<A: App>(app: &mut A) -> Dispatcher {
        let nav = app.navigable().is_some();
        let tabs = app.tabbed().is_some();
        let preview = app.preview_scroll().is_some();

        let mut all = Commands::default();
        if nav {
            all.add(NAV_COMMANDS, NAV_BINDINGS);
        }
        if tabs {
            all.add(TABS, binds::TABS);
            if app.tabbed().is_some_and(|t| t.can_open_close_tabs()) {
                all.add(DYNAMIC_TABS, binds::DYNAMIC_TABS);
            }
        }
        if preview {
            all.add(PREVIEW_COMMANDS, PREVIEW_BINDINGS);
        }

        let mut groups = app.groups().to_vec();
        if tabs && groups.iter().all(|g| g.prefix != TAB_GROUP.prefix) {
            groups.push(TAB_GROUP);
        }

        all.add(RUNNER, binds::RUNNER);
        all.add(LOGS, binds::LOGS);
        if groups.iter().all(|g| g.prefix != LOG_GROUP.prefix) {
            groups.push(LOG_GROUP);
        }
        all.extend(&app.commands());

        let mut contexts = app.contexts();
        if contexts.is_empty() {
            contexts.push(Commands::default());
        }
        let leader = app.leader();
        let keymaps = contexts
            .iter()
            .map(|own| {
                let mut all = all.clone();
                all.extend(own);
                for (i, a) in all.commands.iter().enumerate() {
                    assert!(
                        all.commands[..i].iter().all(|b| b.id != a.id),
                        "command {} is registered twice",
                        a.id
                    );
                }
                Keymap::new(leader, &all, &groups)
            })
            .collect::<Vec<Keymap>>();

        // Every context reads the same config, so its problems repeat from keymap to keymap.
        let mut problems: Vec<&str> =
            keymaps.iter().flat_map(|k| k.problems()).map(String::as_str).collect();
        problems.dedup();
        let notice = problems.first().map(|first| {
            let more = problems.len() - 1;
            let text = if more == 0 {
                format!("config: {first}")
            } else {
                format!("config: {first} (and {more} more, see the log)")
            };
            (Notice::new(text, true), Instant::now())
        });

        Dispatcher { keymaps, nav, tabs, preview, notice }
    }

    /// Handles one event: an app that claims it gets it as is, else keys go through the keymap.
    pub fn handle_event<S: App>(
        &mut self,
        app: &mut S,
        ev: &Event,
        host: &mut dyn Host,
    ) -> Request {
        if self.preview
            && matches!(ev, Event::Mouse(_))
            && app.preview_scroll().is_some_and(|p| p.wheel(ev))
        {
            return Request::None;
        }
        let Event::Key(key) = ev else { return app.on_event(ev, host) };
        if key.kind == KeyEventKind::Release {
            return Request::None;
        }
        if app.captures_input(ev) {
            return app.on_event(ev, host);
        }
        app.on_keypress();
        let ctx = self.context_index(app.context());
        match self.keymaps[ctx].feed(key) {
            Feed::Run(id) => self.run_command(app, id, host),
            Feed::NoBinding => {
                app.on_unbound_keys(self.keymaps[ctx].rejected());
                Request::None
            }
            Feed::Unbound => {
                if self.tabs
                    && let KeyCode::Char(c @ '1'..='9') = key.code
                    && !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && let Some(tabs) = app.tabbed()
                {
                    tabs.tab_select(c as usize - '1' as usize);
                    return Request::None;
                }
                app.on_event(ev, host)
            }
            Feed::Pending | Feed::Cancelled => Request::None,
        }
    }

    /// Runs a command by id: the shared ones here, the tool's own on the app.
    pub fn run_command<S: App>(
        &mut self,
        app: &mut S,
        id: &'static str,
        host: &mut dyn Host,
    ) -> Request {
        log::debug!("command {id}");
        match id {
            "palette" => Request::Palette,
            "help" => Request::Help,
            "log.open" => {
                let notice = logs::open(host);
                self.say(notice);
                Request::None
            }
            "log.level" => {
                let notice = logs::change_level();
                self.say(notice);
                Request::None
            }
            _ if self.nav && NAV_COMMANDS.iter().any(|a| a.id == id) => {
                if let Some(nav) = app.navigable() {
                    run_nav(nav, id);
                }
                Request::None
            }
            _ if self.preview && PREVIEW_COMMANDS.iter().any(|a| a.id == id) => {
                if let Some(p) = app.preview_scroll() {
                    p.run(id);
                }
                Request::None
            }
            _ if self.tabs && id.starts_with("tab.") => {
                if let Some(tabs) = app.tabbed() {
                    run_tab_command(tabs, id);
                }
                Request::None
            }
            _ => app.run_command(id, host),
        }
    }

    /// Shows `notice` over the foot of the screen for a moment.
    fn say(&mut self, notice: Notice) {
        log::debug!("{}", notice.text);
        self.notice = Some((notice, Instant::now()));
    }

    /// The message of the last shared command while it is still to be shown.
    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref().filter(|(_, at)| at.elapsed() < NOTICE_TIME).map(|(n, _)| n)
    }

    /// Drops the message once its time is over; returns whether it did, so the screen is drawn
    /// again without it.
    fn clear_old_notice(&mut self) -> bool {
        let old = self.notice.as_ref().is_some_and(|(_, at)| at.elapsed() >= NOTICE_TIME);
        if old {
            self.notice = None;
        }

        old
    }

    /// The keymap of a context, clamped so an app reporting a context it did not register still
    /// gets one.
    fn context_index(&self, ctx: usize) -> usize {
        ctx.min(self.keymaps.len() - 1)
    }

    /// The pending key-prefix menu of a context, to draw over the app.
    pub fn leader_menu(&self, ctx: usize) -> Option<Menu> {
        self.keymaps[self.context_index(ctx)].menu()
    }

    /// Every command of a context with its keys, for the help and the palette.
    pub fn palette_rows(&self, ctx: usize) -> Vec<Row> {
        self.keymaps[self.context_index(ctx)].rows()
    }
}

/// Carries out one shared tab command on the app.
fn run_tab_command(tabs: &mut dyn Tabbed, id: &str) {
    match id {
        "tab.next" => tabs.tab_next(),
        "tab.prev" => tabs.tab_prev(),
        "tab.new" => tabs.tab_open(),
        "tab.reopen" => tabs.tab_reopen(),
        "tab.duplicate" => tabs.tab_duplicate(),
        "tab.move_left" => tabs.tab_move(-1),
        "tab.move_right" => tabs.tab_move(1),
        "tab.close" => tabs.tab_close(),
        _ => {}
    }
}

/// Opens the controlling terminal, so stdout stays free for the caller.
fn open() -> io::Result<Term> {
    let tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
    Terminal::new(CrosstermBackend::new(tty))
}

/// Puts the terminal into the full-screen raw mode the tools draw in.
fn enter(term: &mut Term) -> io::Result<()> {
    enable_raw_mode()?;
    execute!(term.backend_mut(), EnterAlternateScreen, EnableMouseCapture, Clear(ClearType::All))?;
    // Not `Terminal::clear`: it asks the terminal for the cursor position, and that question goes
    // to stdout, which a tool that prints its result there (`pick`) has redirected.
    let area = term.size()?;
    term.resize(Rect::from(area))
}

/// Gives the terminal back to the runner.
fn leave(term: &mut Term) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(term.backend_mut(), DisableMouseCapture, LeaveAlternateScreen)
}

/// Draws the app and the overlays when something changed, then handles input until the app
/// asks to quit.
fn event_loop<S: App>(
    tool: &'static str,
    dispatcher: &mut Dispatcher,
    term: &mut Term,
    app: &mut S,
) -> io::Result<()> {
    let theme = Theme::load();
    let cx = Context::new(&theme);
    let mut help: Option<Help> = None;
    let mut dirty = true;
    loop {
        if dirty {
            let ctx = app.context();
            term.draw(|f| {
                let area = f.area();
                app.render(&cx, area, f.buffer_mut());
                if let Some(notice) = dispatcher.notice() {
                    let foot = Rect { y: area.bottom().saturating_sub(1), height: 1, ..area };
                    Footer::Notice(notice).render(&cx, foot, f.buffer_mut());
                }
                if let Some(menu) = dispatcher.leader_menu(ctx) {
                    render_menu(area, f.buffer_mut(), &cx, &menu);
                }
                if let Some(h) = help.as_mut() {
                    h.render(area, f.buffer_mut(), &cx, "Keys", &dispatcher.palette_rows(ctx));
                }
                cx.motion.finish(f.buffer_mut(), cx.theme);
            })?;
        }
        if !event::poll(cx.motion.poll_timeout(app.tick_interval()))? {
            dirty = app.on_tick() || cx.motion.take_redraw() || dispatcher.clear_old_notice();
            continue;
        }
        let ev = event::read()?;
        dirty = true;
        if matches!(ev, Event::Resize(..)) {
            continue;
        }
        // Mouse capture reports every move and click too; only the wheel means something, and the rest
        // must not cost a redraw.
        if let Event::Mouse(m) = &ev
            && !matches!(m.kind, MouseEventKind::ScrollUp | MouseEventKind::ScrollDown)
        {
            dirty = false;
            continue;
        }
        // The help is modal: it takes the keys until it closes.
        if let (Some(h), Event::Key(key)) = (help.as_mut(), &ev) {
            if !h.key(key) {
                help = None;
            }
            continue;
        }
        match dispatcher.handle_event(app, &ev, term) {
            Request::Quit => return Ok(()),
            Request::Help => help = Some(Help::default()),
            Request::Palette => {
                let rows = dispatcher.palette_rows(app.context());
                match with_overlay(term, || choose(tool, &rows, "Commands"))? {
                    Ok(Some(id)) => {
                        if dispatcher.run_command(app, id, term) == Request::Quit {
                            return Ok(());
                        }
                    }
                    Ok(None) => {}
                    Err(problem) => dispatcher.say(Notice::new(problem, true)),
                }
            }
            Request::None => {}
        }
    }
}

/// Tests for the app runner.
#[cfg(test)]
mod tests;
