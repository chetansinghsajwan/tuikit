//! The relative time column: how long before or after a reference each log is. The reference is
//! now, the log shown above, or a time the user types.

/// A reference time typed by the user.
mod reference;

pub use reference::parse_reference;

use jiff::Timestamp;
use std::time::Duration;
use utils::time::duration;

/// What the relative time column counts from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Relative {
    /// Now: `5m ago`.
    #[default]
    Now,

    /// The log shown above: `+120ms`.
    Previous,

    /// A time the user typed: `+3.2s` after it, `-3.2s` before it.
    At(Timestamp),
}

impl Relative {
    /// The column text of a log at `time`. `before` is the time of the log shown above it, if it
    /// has one; `now` is the moment the screen is drawn.
    pub fn text(self, time: Timestamp, before: Option<Timestamp>, now: Timestamp) -> String {
        match self {
            Relative::Now => {
                let age = now.as_millisecond() - time.as_millisecond();
                match age {
                    ..0 => format!("in {}", span(age)),
                    0..1000 => "now".to_string(),
                    _ => format!("{} ago", span(age)),
                }
            }
            Relative::Previous => before.map(|before| signed(time, before)).unwrap_or_default(),
            Relative::At(at) => signed(time, at),
        }
    }

    /// What the footer and the facts line call it.
    pub fn name(self) -> &'static str {
        match self {
            Relative::Now => "now",
            Relative::Previous => "previous log",
            Relative::At(_) => "a time",
        }
    }
}

/// `+3.2s` when `time` is after `from`, `-3.2s` when before.
fn signed(time: Timestamp, from: Timestamp) -> String {
    let delta = time.as_millisecond() - from.as_millisecond();
    format!("{}{}", if delta < 0 { '-' } else { '+' }, span(delta))
}

/// The length of `millis`, whichever way it points.
fn span(millis: i64) -> String {
    duration(Duration::from_millis(millis.unsigned_abs()))
}

/// Tests for the relative text.
#[cfg(test)]
mod tests;
