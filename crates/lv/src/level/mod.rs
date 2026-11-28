//! Log levels and how a line tells its own. A level comes from a `level=warn` or `"level":"warn"`
//! field (logfmt and JSON lines, pino's numbers too), else from an upper-case word at the start of
//! a plain line (`2026-11-29 ERROR failed`). Lower-case words in plain text are prose, not levels.

/// How much of a line is looked at: the level sits at the start, and a line can be megabytes.
pub const HEAD: usize = 512;

/// The keys whose value is the level, in the order tried.
const KEYS: &[&str] = &["level", "severity", "lvl", "levelname"];

/// How serious a line is, from the least. `Unknown` is a line that does not say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Level {
    #[default]
    Unknown,
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl Level {
    /// The five-letter name shown in the level column; empty for `Unknown`.
    pub fn label(self) -> &'static str {
        match self {
            Level::Unknown => "",
            Level::Trace => "TRACE",
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
            Level::Fatal => "FATAL",
        }
    }

    /// The level a filter set to `self` moves to: all, debug, info, warn, error, then all again.
    /// Trace is below debug, so it only shows with "all".
    pub fn next_filter(self) -> Level {
        match self {
            Level::Unknown | Level::Trace => Level::Debug,
            Level::Debug => Level::Info,
            Level::Info => Level::Warn,
            Level::Warn => Level::Error,
            Level::Error | Level::Fatal => Level::Unknown,
        }
    }

    /// The level a word names (`warn`, `WARNING`, `err`), ignoring case.
    pub fn parse(word: &str) -> Option<Level> {
        const NAMES: &[(&str, Level)] = &[
            ("trace", Level::Trace),
            ("trc", Level::Trace),
            ("verbose", Level::Trace),
            ("debug", Level::Debug),
            ("dbg", Level::Debug),
            ("info", Level::Info),
            ("information", Level::Info),
            ("notice", Level::Info),
            ("warn", Level::Warn),
            ("warning", Level::Warn),
            ("wrn", Level::Warn),
            ("error", Level::Error),
            ("err", Level::Error),
            ("severe", Level::Error),
            ("fatal", Level::Fatal),
            ("critical", Level::Fatal),
            ("crit", Level::Fatal),
            ("panic", Level::Fatal),
            ("emerg", Level::Fatal),
            ("alert", Level::Fatal),
        ];
        NAMES.iter().find(|(name, _)| word.eq_ignore_ascii_case(name)).map(|&(_, level)| level)
    }

    /// pino's numeric levels (10 trace to 60 fatal).
    fn from_number(number: u32) -> Option<Level> {
        match number {
            10 => Some(Level::Trace),
            20 => Some(Level::Debug),
            30 => Some(Level::Info),
            40 => Some(Level::Warn),
            50 => Some(Level::Error),
            60 => Some(Level::Fatal),
            _ => None,
        }
    }
}

/// The level of `line`, or `Unknown` when it does not say.
pub fn detect(line: &str) -> Level {
    let head = head(line);
    keyed(head).or_else(|| plain(head)).unwrap_or_default()
}

/// The first `HEAD` bytes of `line`, cut at a character boundary.
fn head(line: &str) -> &str {
    let mut end = line.len().min(HEAD);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    &line[..end]
}

/// The level in a `key=value` or `"key":"value"` field of `head`.
fn keyed(head: &str) -> Option<Level> {
    for key in KEYS {
        for (at, _) in head.match_indices(key) {
            let starts_word = head[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            if !starts_word {
                continue;
            }
            let rest = head[at + key.len()..].trim_start_matches('"');
            let Some(rest) = rest.strip_prefix(['=', ':']) else { continue };
            let rest = rest.trim_start_matches([' ', '"']);
            let word: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            if let Ok(number) = word.parse::<u32>() {
                if let Some(level) = Level::from_number(number) {
                    return Some(level);
                }
            } else if let Some(level) = Level::parse(&word) {
                return Some(level);
            }
        }
    }
    None
}

/// The first upper-case level word near the start of a plain line.
fn plain(head: &str) -> Option<Level> {
    /// Past this a word is part of the message, not the line's prefix.
    const PREFIX: usize = 200;
    let mut end = head.len().min(PREFIX);
    while !head.is_char_boundary(end) {
        end -= 1;
    }
    head[..end]
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().all(|c| c.is_ascii_uppercase()))
        .find_map(Level::parse)
}

/// Tests for level detection.
#[cfg(test)]
mod tests;
