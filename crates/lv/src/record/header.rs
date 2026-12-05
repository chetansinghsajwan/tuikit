//! The head of a text log line: its time stamp, level and subject, and where the message starts.
//! Two shapes are known, the ones tuikit and helix write, and a stamp followed by a bare level or
//! nothing known.
//!
//! ```text
//! 2026-12-04 12:33:25.510 INFO  app: fe starts                         tuikit
//! 2026-12-04T12:36:50.591 helix_lsp::transport [ERROR] server stopped  helix
//! ```

use super::stamp;
use crate::level::Level;
use jiff::Timestamp;

/// What a line's head says, and the rest of the text after it.
pub struct Header<'a> {
    pub time: Timestamp,
    pub level: Option<Level>,
    pub subject: &'a str,
    pub message: &'a str,
}

/// The head of `text`; `None` when it does not start with a time stamp.
pub fn parse(text: &str) -> Option<Header<'_>> {
    let (time, len) = stamp::leading(text)?;
    let rest = text[len..].trim_start_matches(' ');
    let (first, after_first) = token(rest);
    let (second, after_second) = token(after_first.trim_start_matches([' ', '\t']));

    // helix: `target [LEVEL] message`.
    if let Some(level) = bracketed(second) {
        return Some(Header {
            time,
            level: Some(level),
            subject: first,
            message: after_second.trim_start(),
        });
    }
    // `[LEVEL] message`.
    if let Some(level) = bracketed(first) {
        return Some(Header {
            time,
            level: Some(level),
            subject: "",
            message: after_first.trim_start(),
        });
    }
    // tuikit: `LEVEL subject: message`, or `LEVEL message`.
    if let Some(level) = Level::parse(first) {
        return Some(match second.strip_suffix(':').filter(|word| is_subject(word)) {
            Some(subject) => {
                Header { time, level: Some(level), subject, message: after_second.trim_start() }
            }
            None => {
                Header { time, level: Some(level), subject: "", message: after_first.trim_start() }
            }
        });
    }
    Some(Header { time, level: None, subject: "", message: rest })
}

/// Whether `line` starts with a time stamp, so it begins a record of a timestamped log.
pub fn is_stamped(line: &str) -> bool {
    stamp::leading(line).is_some()
}

/// The first word of `text` and the text from the blank after it.
fn token(text: &str) -> (&str, &str) {
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    text.split_at(end)
}

/// The level in a `[WARN]` word.
fn bracketed(word: &str) -> Option<Level> {
    Level::parse(word.strip_prefix('[')?.strip_suffix(']')?)
}

/// Whether `word` can name a module or a target (`app`, `fe::app`, `helix-term`).
fn is_subject(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_alphanumeric() || "_:.-/".contains(c))
}
