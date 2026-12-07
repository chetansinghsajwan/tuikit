//! The viewer screen: the rows of the log, and the state that is the user's (cursor, level filter,
//! search, whether it follows the end).

use crate::level::Level;
use crate::record::Record;
use crate::relative::{self, Relative};
use crate::search::Search;
use crate::source::{Change, Source};
use crate::zone;
use app::{App, Host, Navigable, Request};
use jiff::Timestamp;
use jiff::tz::TimeZone;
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

/// The preview of the log under the cursor.
mod preview;

use draw::{Columns, Seen};

/// What the footer is busy with: nothing, or a text being typed for a command.
enum Mode {
    Normal,
    Prompt(Ask, Input),
}

/// What a typed text is for: the search in the footer, the others in a popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    Search,
    RelativeAt,
    Zone,
    GoSerial,
    GoTime,
}

impl Ask {
    /// The title of the popup that asks this, or `None` for the search, which stays in the footer
    /// because the matches change as you type.
    fn popup_title(self) -> Option<&'static str> {
        match self {
            Ask::Search => None,
            Ask::RelativeAt => Some("relative to"),
            Ask::Zone => Some("time zone"),
            Ask::GoSerial => Some("go to serial number"),
            Ask::GoTime => Some("go to time"),
        }
    }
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

    /// The records the level filter lets through, as record numbers in order; `None` when it lets all.
    shown: Option<Vec<usize>>,

    /// Records below this level are hidden; `Unknown` shows everything.
    min_level: Level,

    /// Whether the cursor stays on the newest record as the log grows. It is on while the cursor is on
    /// the last row, so moving up stops it and moving back down starts it again.
    is_following: bool,
    search: Option<Search>,
    mode: Mode,
    message: Option<Notice>,

    /// The zone times are shown in.
    zone: TimeZone,

    /// What the relative time column counts from, and whether the time columns show at all.
    relative: Relative,
    show_time: bool,
    show_relative: bool,

    /// Whether the preview shows, how it is scrolled, and which log it was last drawn for (so a
    /// new log starts at its top).
    show_preview: bool,
    preview_scroll: ui::core::PreviewScroll,
    preview_for: Option<usize>,

    /// The second the screen was last drawn for, so the relative time to now moves on.
    second: i64,

    /// Which optional columns the first records have anything for, and how many were looked at.
    seen: Seen,
    looked_at: usize,
}

impl Viewer {
    /// Opens `source` with the cursor on its newest record and following it, or on the first record
    /// when `at_top`.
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
            zone: TimeZone::system(),
            relative: Relative::default(),
            show_time: true,
            show_relative: true,
            show_preview: false,
            preview_scroll: ui::core::PreviewScroll::default(),
            preview_for: None,
            second: Timestamp::now().as_second(),
            seen: Seen::default(),
            looked_at: 0,
        };
        viewer.look_for_columns();
        viewer.list.set_len(viewer.count());
        if !at_top {
            viewer.list.move_to_bottom();
        }
        viewer
    }

    /// Looks at the first records for a time and a subject, so the log shows those columns when it
    /// has them. A few hundred are enough to tell the format.
    fn look_for_columns(&mut self) {
        const SAMPLE: usize = 200;
        while self.looked_at < self.source.len().min(SAMPLE) && self.seen != Seen::BOTH {
            let record = Record::parse(&self.source.text(self.looked_at));
            self.seen.time |= record.time.is_some();
            self.seen.subject |= !record.subject.is_empty();
            self.looked_at += 1;
        }
    }

    /// The columns to draw: the optional ones the log has something for and the user did not hide.
    fn columns(&self) -> Columns {
        Columns {
            time: self.seen.time && self.show_time,
            relative: self.seen.time && self.show_relative,
            subject: self.seen.subject,
        }
    }

    /// How many rows are shown.
    fn count(&self) -> usize {
        self.shown.as_ref().map_or_else(|| self.source.len(), Vec::len)
    }

    /// The record number a row shows.
    fn record_at(&self, row: usize) -> usize {
        self.shown.as_ref().map_or(row, |shown| shown.get(row).copied().unwrap_or(row))
    }

    /// The record under the cursor, if there are records.
    fn selected_record(&self) -> Option<usize> {
        (self.count() > 0).then(|| self.record_at(self.list.cursor()))
    }

    /// Puts the cursor on `record`, or on the first row after it when the filter hides it.
    fn select_record(&mut self, record: usize) {
        let row = match &self.shown {
            Some(shown) => shown.partition_point(|&shown| shown < record),
            None => record,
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

    /// Hides the records below `level`, keeping the cursor on its record.
    fn set_min_level(&mut self, level: Level) {
        let keep = self.selected_record();
        self.min_level = level;
        self.shown = (level > Level::Unknown)
            .then(|| (0..self.source.len()).filter(|&i| self.source.level(i) >= level).collect());
        self.list.set_len(self.count());
        match keep {
            Some(record) => self.select_record(record),
            None => self.sync_follow(),
        }
    }

    /// Takes in the records added at the end (`before` is how many there were); follows them when
    /// following. The record that was last is looked at again: a continuation line may have made it
    /// longer.
    fn extend(&mut self, before: usize) {
        let from = before.saturating_sub(1);
        if let Some(shown) = &mut self.shown {
            shown.retain(|&record| record < from);
            let min = self.min_level;
            shown.extend((from..self.source.len()).filter(|&i| self.source.level(i) >= min));
        }
        self.look_for_columns();
        self.list.set_len(self.count());
        if self.is_following {
            self.list.move_to_bottom();
        }
    }

    /// Starts over after the file was replaced.
    fn restart(&mut self) {
        let level = self.min_level;
        self.seen = Seen::default();
        self.looked_at = 0;
        self.look_for_columns();
        self.set_min_level(level);
        self.list.reset();
        self.list.set_len(self.count());
        self.list.move_to_bottom();
        self.is_following = true;
    }

    /// Moves the cursor to the next (or previous) row whose record has the searched text, wrapping at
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
            if search.is_match(&self.source.text(self.record_at(row))) {
                self.list.set_cursor(row);
                self.sync_follow();
                if wrapped {
                    self.say(format!("{} wrapped around", search.text()), false);
                }
                return;
            }
        }
        self.say(format!("no record has {}", search.text()), true);
    }

    /// The time of record `index`, or of the nearest timed one before it: a few logs of a stamped
    /// log have none (a stray line), and the search below needs a time at every probe.
    fn time_near(&self, index: usize) -> Option<Timestamp> {
        const REACH: usize = 64;
        (index.saturating_sub(REACH)..=index)
            .rev()
            .find_map(|i| Record::parse(&self.source.text(i)).time)
    }

    /// Puts the cursor on the first log at or after `time`, or on the last when all are before it.
    /// The logs are taken to be in order of time, which a log is.
    fn go_to_time(&mut self, time: Timestamp) {
        let (mut low, mut high) = (0, self.source.len());
        while low < high {
            let middle = low + (high - low) / 2;
            if self.time_near(middle).is_some_and(|at| at < time) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        if low >= self.source.len() {
            self.say("every log is before that time", false);
        }
        match self.source.len().checked_sub(1) {
            Some(last) => self.select_record(low.min(last)),
            None => self.say("no logs yet", true),
        }
    }

    /// Opens the prompt for `ask`, with `text` to start from.
    fn ask(&mut self, ask: Ask, text: String) {
        self.mode = Mode::Prompt(ask, Input::new(text));
    }

    /// Feeds a key to the prompt.
    fn typing(&mut self, ev: &ratatui::crossterm::event::Event) -> Request {
        let Mode::Prompt(ask, mut input) = std::mem::replace(&mut self.mode, Mode::Normal) else {
            return Request::None;
        };
        match ui::components::prompt::typed(&mut input, ev) {
            Typed::Submit(text) => self.submit(ask, &text),
            Typed::Cancel => {}
            Typed::Editing => self.mode = Mode::Prompt(ask, input),
        }
        Request::None
    }

    /// Carries out what was typed for `ask`.
    fn submit(&mut self, ask: Ask, text: &str) {
        match ask {
            Ask::Search => {
                self.search = Search::new(text);
                if self.search.is_some() {
                    self.find(true, true);
                }
            }
            Ask::RelativeAt => {
                match relative::parse_reference(text, &self.zone, Timestamp::now()) {
                    Some(time) => self.relative = Relative::At(time),
                    None => self.say(format!("{text} is not a time"), true),
                }
            }
            Ask::Zone => match zone::parse(text) {
                Ok(zone) => self.zone = zone,
                Err(problem) => self.say(problem, true),
            },
            Ask::GoSerial => match text.trim().parse::<usize>() {
                Ok(serial) if (1..=self.source.len()).contains(&serial) => {
                    self.select_record(serial - 1);
                    if self.selected_record() != Some(serial - 1) {
                        self.say(format!("log {serial} is hidden by the level filter"), true);
                    }
                }
                _ => self.say(format!("{text} is not a serial number of a log"), true),
            },
            Ask::GoTime => match relative::parse_reference(text, &self.zone, Timestamp::now()) {
                Some(time) => self.go_to_time(time),
                None => self.say(format!("{text} is not a time"), true),
            },
        }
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
        self.draw_prompt_popup(cx, area, buf);
    }

    /// A search being typed: the keys are the prompt's.
    fn captures_input(&self, _ev: &ratatui::crossterm::event::Event) -> bool {
        matches!(self.mode, Mode::Prompt(..))
    }

    fn on_event(&mut self, ev: &ratatui::crossterm::event::Event, _host: &mut dyn Host) -> Request {
        self.typing(ev)
    }

    fn run_command(&mut self, id: &'static str, _host: &mut dyn Host) -> Request {
        match id {
            "search.start" => {
                let text = self.search.as_ref().map(|s| s.text().to_string()).unwrap_or_default();
                self.ask(Ask::Search, text);
            }
            "search.next" => self.find(true, false),
            "search.prev" => self.find(false, false),
            "search.clear" => self.search = None,
            "level.error" => self.set_min_level(Level::Error),
            "level.warn" => self.set_min_level(Level::Warn),
            "level.info" => self.set_min_level(Level::Info),
            "level.debug" => self.set_min_level(Level::Debug),
            "level.trace" => self.set_min_level(Level::Trace),
            "level.all" => self.set_min_level(Level::Unknown),
            "go.serial" => self.ask(Ask::GoSerial, String::new()),
            "go.time" => self.ask(Ask::GoTime, String::new()),
            "follow.toggle" => {
                if self.is_following {
                    self.is_following = false;
                } else {
                    self.list.move_to_bottom();
                    self.is_following = true;
                }
            }
            "view.preview" => self.show_preview = !self.show_preview,
            "time.toggle" => self.show_time = !self.show_time,
            "relative.toggle" => self.show_relative = !self.show_relative,
            "relative.now" => self.relative = Relative::Now,
            "relative.previous" => self.relative = Relative::Previous,
            "relative.at" => self.ask(Ask::RelativeAt, String::new()),
            "zone.set" => self.ask(Ask::Zone, zone::name(&self.zone)),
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

    /// Looks for new records; only draws again when there are some, or when the second moved under
    /// a time counted from now.
    fn on_tick(&mut self) -> bool {
        let before = self.source.len();
        let changed = match self.source.refresh() {
            Change::None => false,
            Change::Grew => {
                self.extend(before);
                true
            }
            Change::Reset => {
                self.restart();
                true
            }
        };
        let second = Timestamp::now().as_second();
        let counts_from_now = self.columns().relative && self.relative == Relative::Now;
        let moved = counts_from_now && second != self.second;
        self.second = second;
        changed || moved
    }

    fn navigable(&mut self) -> Option<&mut dyn Navigable> {
        Some(self)
    }

    /// The preview scrolls with the shared keys, whether it shows or not: the keys are registered
    /// once, when the viewer starts.
    fn preview_scroll(&mut self) -> Option<&mut ui::core::PreviewScroll> {
        Some(&mut self.preview_scroll)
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
