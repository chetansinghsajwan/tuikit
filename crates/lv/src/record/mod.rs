//! A log record: what one entry of a log says. An entry is a line that starts the record, with
//! the lines that follow it and do not start another (a stack trace, a message with newlines), so a
//! record is one row. The parts the line names (time, level, subject) are taken out of its message,
//! so the row shows each once, in its own column.
//!
//! How a line starts a record depends on the log. In a log whose lines carry a time stamp
//! (tuikit's, helix's), only a line with a stamp does, so a continuation line may start with
//! anything. In any other log a line starts a record unless it is indented.

/// Logs that name their parts: JSON lines and logfmt.
mod fields;

/// The head of a text line: stamp, level, subject.
mod header;

/// Time stamps, and how a time is shown.
pub mod stamp;

use crate::level::{self, Level};
use jiff::Timestamp;

/// What a record says, from its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// When it was logged, if it says.
    pub time: Option<Timestamp>,
    pub level: Level,

    /// The module or component that logged, if it says.
    pub subject: String,

    /// The text without the parts above. It can have several lines.
    pub message: String,
}

impl Record {
    /// What `text`, the whole record, says.
    pub fn parse(text: &str) -> Record {
        let level = level_of(text);
        if text.starts_with('{')
            && let Some(record) = fields::json(text)
        {
            return Record { level, ..record };
        }
        if let Some(head) = header::parse(text) {
            return Record {
                time: Some(head.time),
                level,
                subject: head.subject.to_string(),
                message: head.message.to_string(),
            };
        }
        if let Some(record) = fields::logfmt(text) {
            return Record { level, ..record };
        }
        Record { time: None, level, subject: String::new(), message: text.to_string() }
    }
}

/// The level of a record from the start of its text.
pub fn level_of(head: &str) -> Level {
    header::parse(head).and_then(|head| head.level).unwrap_or_else(|| level::detect(head))
}

/// Whether `line` starts a record. `after_stamped` is whether the record before it started with a
/// time stamp, which makes it a timestamped log; `None` when there is no record before.
pub fn starts_record(line: &str, after_stamped: Option<bool>) -> bool {
    let Some(after_stamped) = after_stamped else { return true };
    if header::is_stamped(line) || line.starts_with('{') {
        return true;
    }
    !after_stamped && !line.starts_with([' ', '\t'])
}

/// Whether the record that starts with `line` starts with a time stamp.
pub fn is_stamped(line: &str) -> bool {
    header::is_stamped(line)
}

/// Tests for the parse.
#[cfg(test)]
mod tests;
