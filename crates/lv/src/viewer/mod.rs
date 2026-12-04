//! The viewer screen: the rows of the log, and the state that is the user's (cursor, level filter,
//! search, whether it follows the end).

use crate::level::Level;
use crate::search::Search;
use crate::source::{Change, Source};
use app::{App, Host, Navigable, Request};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::io::IsTerminal;
use std::path::PathBuf;
use tui_input::Input;
use ui::components::footer::Notice;
use ui::components::prompt::Typed;
use ui::components::table::Table;

/// Drawing: the columns, a row, the facts line and the footer.
mod draw;

/// What the footer is busy with: nothing, or a search being typed.
enum Mode {
    Normal,
    Search(Input),
}

/// What the viewer starts from.
pub struct Options {
    /// The log file to open; without one, standard input is read.
    pub file: Option<PathBuf>,

    /// Start on the first line instead of the newest.
    pub top: bool,
}

/// The viewer: the log plus what the user chose to see.
pub struct Viewer {
    source: Source,

    /// The cursor, the scroll and the widths of the rows shown.
    list: Table,

    /// The lines the level filter lets through, as line numbers in order; `None` when it lets all.
    shown: Option<Vec<usize>>,

    /// Lines below this level are hidden; `Unknown` shows everything.
    min_level: Level,

    /// Whether the cursor stays on the newest line as the log grows. It is on while the cursor is on
    /// the last row, so moving up stops it and moving back down starts it again.
    is_following: bool,
    search: Option<Search>,
    mode: Mode,
    message: Option<Notice>,
}

impl Viewer {
    /// Opens `source` with the cursor on its newest line and following it, or on the first line when
    /// `at_top`.
    pub fn new(source: Source, at_top: bool) -> Viewer {
        let mut viewer = Viewer {
            source,
            list: Table::new(),
            shown: None,
            min_level: Level::Unknown,
            is_following: !at_top,
            search: None,
            mode: Mode::Normal,
            message: None,
        };
        viewer.list.set_len(viewer.count());
        if !at_top {
            viewer.list.move_to_bottom();
        }
        viewer
    }

    /// How many rows are shown.
    fn count(&self) -> usize {
        self.shown.as_ref().map_or_else(|| self.source.len(), Vec::len)
    }

    /// The line number a row shows.
    fn line_at(&self, row: usize) -> usize {
        self.shown.as_ref().map_or(row, |shown| shown.get(row).copied().unwrap_or(row))
    }

    /// The line under the cursor, if there are lines.
    fn selected_line(&self) -> Option<usize> {
        (self.count() > 0).then(|| self.line_at(self.list.cursor()))
    }

    /// Puts the cursor on `line`, or on the first row after it when the filter hides it.
    fn select_line(&mut self, line: usize) {
        let row = match &self.shown {
            Some(shown) => shown.partition_point(|&shown| shown < line),
            None => line,
        };
        self.list.set_cursor(row);
        self.sync_follow();
    }

    /// Follows the log exactly while the cursor is on the last row.
    fn sync_follow(&mut self) {
        self.is_following = self.count() > 0 && self.list.cursor() + 1 == self.count();
    }

    /// Shows a message until the next key press.
    fn say(&mut self, text: impl Into<String>, is_error: bool) {
        self.message = Some(Notice::new(text, is_error));
    }

    /// Hides the lines below `level`, keeping the cursor on its line.
    fn set_min_level(&mut self, level: Level) {
        let keep = self.selected_line();
        self.min_level = level;
        self.shown = (level > Level::Unknown)
            .then(|| (0..self.source.len()).filter(|&i| self.source.level(i) >= level).collect());
        self.list.set_len(self.count());
        match keep {
            Some(line) => self.select_line(line),
            None => self.sync_follow(),
        }
    }

    /// Takes in the lines added at the end (`before` is how many there were); follows them when
    /// following. The line that was last is looked at again: it may have been unfinished.
    fn extend(&mut self, before: usize) {
        let from = before.saturating_sub(1);
        if let Some(shown) = &mut self.shown {
            shown.retain(|&line| line < from);
            let min = self.min_level;
            shown.extend((from..self.source.len()).filter(|&i| self.source.level(i) >= min));
        }
        self.list.set_len(self.count());
        if self.is_following {
            self.list.move_to_bottom();
        }
    }

    /// Starts over after the file was replaced.
    fn restart(&mut self) {
        let level = self.min_level;
        self.set_min_level(level);
        self.list.reset();
        self.list.set_len(self.count());
        self.list.move_to_bottom();
        self.is_following = true;
    }

    /// Moves the cursor to the next (or previous) row whose line has the searched text, wrapping at
    /// the ends. `from_cursor` lets the row under the cursor itself match (a search just typed).
    fn find(&mut self, is_forward: bool, from_cursor: bool) {
        let Some(search) = self.search.clone() else {
            self.say("nothing to search for: press / and type", true);
            return;
        };
        let count = self.count();
        if count == 0 {
            return;
        }
        let cursor = self.list.cursor();
        let first = match (is_forward, from_cursor) {
            (_, true) => cursor,
            (true, false) => (cursor + 1) % count,
            (false, false) => (cursor + count - 1) % count,
        };
        for step in 0..count {
            let (row, wrapped) = if is_forward {
                ((first + step) % count, first + step >= count)
            } else {
                ((first + count - step % count) % count, step > first)
            };
            if search.is_match(&self.source.line(self.line_at(row))) {
                self.list.set_cursor(row);
                self.sync_follow();
                if wrapped {
                    self.say(format!("{} wrapped around", search.text()), false);
                }
                return;
            }
        }
        self.say(format!("no line has {}", search.text()), true);
    }

    /// Feeds a key to the search prompt.
    fn typing(&mut self, ev: &ratatui::crossterm::event::Event) -> Request {
        let Mode::Search(mut input) = std::mem::replace(&mut self.mode, Mode::Normal) else {
            return Request::None;
        };
        match ui::components::prompt::typed(&mut input, ev) {
            Typed::Submit(text) => {
                self.search = Search::new(&text);
                if self.search.is_some() {
                    self.find(true, true);
                }
            }
            Typed::Cancel => {}
            Typed::Editing => self.mode = Mode::Search(input),
        }
        Request::None
    }
}

/// Lets the shared app runner host the viewer.
impl App for Viewer {
    type Args = Options;
    type Error = String;

    /// Opens the log file, or reads a pipe when none is given.
    fn init(args: Options) -> Result<Viewer, String> {
        let source = match &args.file {
            Some(path) => Source::file(path).map_err(|e| format!("{}: {e}", path.display()))?,
            None if std::io::stdin().is_terminal() => {
                return Err("give a log file, or pipe a log into lv".to_string());
            }
            None => Source::stdin(),
        };
        Ok(Viewer::new(source, args.top))
    }

    fn commands(&self) -> keymap::Commands {
        crate::keys::commands()
    }

    fn groups(&self) -> &'static [keymap::Group] {
        crate::keys::GROUPS
    }

    fn render(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        if area.height < 5 || area.width < 20 {
            return;
        }
        let footer = Rect { y: area.bottom() - 1, height: 1, ..area };
        let body = Rect { height: area.height - 1, ..area };
        self.draw_body(cx, body, buf);
        self.draw_footer(cx, footer, buf);
    }

    /// A search being typed: the keys are the prompt's.
    fn captures_input(&self, _ev: &ratatui::crossterm::event::Event) -> bool {
        matches!(self.mode, Mode::Search(_))
    }

    fn on_event(&mut self, ev: &ratatui::crossterm::event::Event, _host: &mut dyn Host) -> Request {
        self.typing(ev)
    }

    fn run_command(&mut self, id: &'static str, _host: &mut dyn Host) -> Request {
        match id {
            "search.start" => {
                let text = self.search.as_ref().map(|s| s.text().to_string()).unwrap_or_default();
                self.mode = Mode::Search(Input::new(text));
            }
            "search.next" => self.find(true, false),
            "search.prev" => self.find(false, false),
            "search.clear" => self.search = None,
            "level.next" => self.set_min_level(self.min_level.next_filter()),
            "level.all" => self.set_min_level(Level::Unknown),
            "follow.toggle" => {
                if self.is_following {
                    self.is_following = false;
                } else {
                    self.list.move_to_bottom();
                    self.is_following = true;
                }
            }
            "quit" => return Request::Quit,
            _ => {}
        }
        Request::None
    }

    fn on_keypress(&mut self) {
        self.message = None;
    }

    /// Tells the user the key sequence they typed does nothing.
    fn on_unbound_keys(&mut self, keys: &str) {
        self.say(format!("{keys} is not bound"), true);
    }

    /// Looks for new lines; only draws again when there are some.
    fn on_tick(&mut self) -> bool {
        let before = self.source.len();
        match self.source.refresh() {
            Change::None => false,
            Change::Grew => {
                self.extend(before);
                true
            }
            Change::Reset => {
                self.restart();
                true
            }
        }
    }

    fn navigable(&mut self) -> Option<&mut dyn Navigable> {
        Some(self)
    }
}

/// The rows are what the shared movement walks. Moving up stops following; reaching the last row
/// starts it again.
impl Navigable for Viewer {
    fn move_by(&mut self, delta: isize) {
        self.list.move_by(delta);
        self.sync_follow();
    }

    fn page_row_count(&self) -> usize {
        self.list.page_row_count()
    }

    fn move_to_top(&mut self) {
        self.list.move_to_top();
        self.sync_follow();
    }

    fn move_to_bottom(&mut self) {
        self.list.move_to_bottom();
        self.sync_follow();
    }
}

/// Tests for the viewer screen.
#[cfg(test)]
mod tests;
