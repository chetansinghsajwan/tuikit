//! The log every tool keeps: what it did and what went wrong, written to a file the tool's own
//! log viewer (`lv`) can open from inside the tool. `app::main` starts it, so a tool only calls
//! `log::info!` and friends.
//!
//! The file is `$XDG_STATE_HOME/<tool>/<tool>.log` (default `~/.local/state`). One line is
//! `2026-11-30 12:34:56.789 INFO  target: message`, which `lv` colors by level. The level starts
//! as `$UI_LOG`, else `log_level` of the config, else `info`, and changes while the tool runs.

use log::{LevelFilter, Log, Metadata, Record};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// A log past this many bytes is set aside as `<tool>.log.old` when the tool starts, so it never
/// grows without end.
const MAX_BYTES: u64 = 2 * 1024 * 1024;

/// The level when neither `$UI_LOG` nor the config names one.
const DEFAULT_LEVEL: LevelFilter = LevelFilter::Info;

/// Where this process writes its log, once `init` has opened it.
static PATH: OnceLock<PathBuf> = OnceLock::new();

/// The logger every `log::` macro of the process reaches.
static LOGGER: FileLogger = FileLogger { file: Mutex::new(None) };

/// Appends each record that passes the level to the log file.
struct FileLogger {
    file: Mutex<Option<File>>,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let line =
            format_line(unix_millis(), record.level(), record.target(), &record.args().to_string());
        if let Ok(mut guard) = self.file.lock()
            && let Some(file) = guard.as_mut()
        {
            // A log that cannot be written must never stop the tool.
            let _ = writeln!(file, "{line}");
        }
    }

    fn flush(&self) {
        if let Ok(mut guard) = self.file.lock()
            && let Some(file) = guard.as_mut()
        {
            let _ = file.flush();
        }
    }
}

/// Opens the log of `tool` and makes it the destination of every `log::` macro; returns the path.
/// `None` when the log cannot be opened: the tool then runs without one. Calling it again does
/// nothing.
pub fn init(tool: &str) -> Option<&'static Path> {
    if let Some(path) = PATH.get() {
        return Some(path);
    }

    let dir = state_dir()?.join(tool);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{tool}.log"));
    set_aside_when_big(&path);
    let file = OpenOptions::new().create(true).append(true).open(&path).ok()?;

    *LOGGER.file.lock().ok()? = Some(file);
    log::set_logger(&LOGGER).ok()?;
    log::set_max_level(start_level(tool));

    Some(PATH.get_or_init(|| path))
}

/// The path of the log of this process, or `None` before `init` or when it could not be opened.
pub fn path() -> Option<&'static Path> {
    PATH.get().map(PathBuf::as_path)
}

/// The level the log is written at now.
pub fn level() -> LevelFilter {
    log::max_level()
}

/// Moves the level one step noisier (error, warn, info, debug, trace) and back to error after
/// trace; returns the new level.
pub fn next_level() -> LevelFilter {
    let next = after(log::max_level());
    log::set_max_level(next);
    next
}

/// The level after `level` in the cycle `next_level` walks.
fn after(level: LevelFilter) -> LevelFilter {
    match level {
        LevelFilter::Off => LevelFilter::Error,
        LevelFilter::Error => LevelFilter::Warn,
        LevelFilter::Warn => LevelFilter::Info,
        LevelFilter::Info => LevelFilter::Debug,
        LevelFilter::Debug => LevelFilter::Trace,
        LevelFilter::Trace => LevelFilter::Error,
    }
}

/// The level the log starts at: `$UI_LOG`, else the config, else `info`. A word that names no
/// level is reported on stderr as `tool: ...` (the log is not open yet, and the screen is not
/// taken over yet) and skipped.
fn start_level(tool: &str) -> LevelFilter {
    let env = std::env::var("UI_LOG").ok().and_then(|word| level_of(tool, "$UI_LOG", word.trim()));
    let config = || {
        let word = crate::config::get().log_level.as_deref()?;
        level_of(tool, "log_level", word)
    };
    env.or_else(config).unwrap_or(DEFAULT_LEVEL)
}

/// The level `word` names, or `None` after printing that `source` holds something else.
fn level_of(tool: &str, source: &str, word: &str) -> Option<LevelFilter> {
    match parse_level(word) {
        Ok(level) => Some(level),
        Err(problem) => {
            eprintln!("{tool}: {source}: {problem}");
            None
        }
    }
}

/// The level `word` names (`off`, `error`, `warn`, `info`, `debug`, `trace`), or what is wrong.
fn parse_level(word: &str) -> Result<LevelFilter, String> {
    word.parse()
        .map_err(|_| format!("`{word}` is not a log level (off, error, warn, info, debug, trace)"))
}

/// `$XDG_STATE_HOME`, else `~/.local/state`.
fn state_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
}

/// Renames a log that has grown past `MAX_BYTES` to `<name>.old`, replacing the one before it.
fn set_aside_when_big(path: &Path) {
    let big = std::fs::metadata(path).is_ok_and(|meta| meta.len() > MAX_BYTES);
    if big {
        let _ = std::fs::rename(path, path.with_extension("log.old"));
    }
}

/// The milliseconds since the Unix epoch.
fn unix_millis() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis())
}

/// One log line: the UTC time, the level, the target and the message, which keeps to one line.
fn format_line(unix_millis: u128, level: log::Level, target: &str, message: &str) -> String {
    let (date, time) = date_and_time(unix_millis);
    let message = message.replace('\n', "\\n");

    format!("{date} {time} {level:<5} {target}: {message}")
}

/// The UTC date (`2026-11-30`) and time (`12:34:56.789`) of a moment.
fn date_and_time(unix_millis: u128) -> (String, String) {
    let seconds = (unix_millis / 1000) as i64;
    let (day, in_day) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));

    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    (
        format!("{year:04}-{month:02}-{date:02}"),
        format!(
            "{:02}:{:02}:{:02}.{:03}",
            in_day / 3600,
            in_day % 3600 / 60,
            in_day % 60,
            unix_millis % 1000
        ),
    )
}

/// Tests for the log line and the level cycle.
#[cfg(test)]
mod tests;
