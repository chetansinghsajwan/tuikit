//! Times in a log: the stamp at the start of a line, the numbers JSON logs use, and how a time is
//! shown.

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::{Offset, TimeZone};

/// The stamp at the start of `text` (`2026-12-04 12:33:25.510`, `2026-12-04T12:36:50.591Z`,
/// `2026-12-04T18:06:50+05:30`) and how many bytes it takes. A stamp with no zone is UTC, as tuikit
/// and helix write theirs.
pub fn leading(text: &str) -> Option<(Timestamp, usize)> {
    let bytes = text.as_bytes();
    let number = |from: usize, len: usize| -> Option<i32> {
        let part = bytes.get(from..from + len)?;
        part.iter()
            .all(u8::is_ascii_digit)
            .then(|| part.iter().fold(0, |sum, digit| sum * 10 + i32::from(digit - b'0')))
    };
    let is_at = |at: usize, allowed: &[u8]| bytes.get(at).is_some_and(|b| allowed.contains(b));

    let (year, month, day) = (number(0, 4)?, number(5, 2)?, number(8, 2)?);
    if !is_at(4, b"-") || !is_at(7, b"-") || !is_at(10, b"T ") {
        return None;
    }
    let (hour, minute, second) = (number(11, 2)?, number(14, 2)?, number(17, 2)?);
    if !is_at(13, b":") || !is_at(16, b":") {
        return None;
    }

    let mut at = 19;
    let mut nanos = 0;
    if is_at(at, b".,") {
        let start = at + 1;
        at = start;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            if at - start < 9 {
                nanos = nanos * 10 + i32::from(bytes[at] - b'0');
            }
            at += 1;
        }
        if at == start {
            return None;
        }
        nanos *= 10_i32.pow(9 - (at - start).min(9) as u32);
    }

    let mut offset = Offset::UTC;
    if is_at(at, b"Z") {
        at += 1;
    } else if is_at(at, b"+-") {
        let sign = if bytes[at] == b'-' { -1 } else { 1 };
        if let Some(hours) = number(at + 1, 2) {
            let (minutes, len) = match (is_at(at + 3, b":"), number(at + 4, 2), number(at + 3, 2)) {
                (true, Some(minutes), _) => (minutes, 6),
                (false, _, Some(minutes)) => (minutes, 5),
                _ => (0, 0),
            };
            if len > 0 {
                offset = Offset::from_seconds(sign * (hours * 3600 + minutes * 60)).ok()?;
                at += len;
            }
        }
    }

    let date_time = DateTime::new(
        year.try_into().ok()?,
        month.try_into().ok()?,
        day.try_into().ok()?,
        hour.try_into().ok()?,
        minute.try_into().ok()?,
        second.try_into().ok()?,
        nanos,
    )
    .ok()?;
    Some((offset.to_timestamp(date_time).ok()?, at))
}

/// A time written as a whole: a stamp, or a number of seconds, milliseconds, microseconds or
/// nanoseconds since the epoch (told apart by size).
pub fn parse(text: &str) -> Option<Timestamp> {
    let text = text.trim();
    match leading(text) {
        Some((time, len)) if len == text.len() => Some(time),
        _ => text.parse::<f64>().ok().and_then(from_epoch),
    }
}

/// The moment a number of seconds, milliseconds, microseconds or nanoseconds since the epoch is.
pub fn from_epoch(value: f64) -> Option<Timestamp> {
    let scale = match value.abs() {
        v if v < 1e11 => 1e9,
        v if v < 1e14 => 1e6,
        v if v < 1e17 => 1e3,
        _ => 1.0,
    };
    Timestamp::from_nanosecond((value * scale) as i128).ok()
}

/// `MM-DD HH:MM:SS.mmm` of `time` in `zone`.
pub fn show(time: Timestamp, zone: &TimeZone) -> String {
    let at = time.to_zoned(zone.clone());
    format!(
        "{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        at.month(),
        at.day(),
        at.hour(),
        at.minute(),
        at.second(),
        at.millisecond()
    )
}

/// `YYYY-MM-DD HH:MM:SS.mmm` of `time` in `zone`.
pub fn show_full(time: Timestamp, zone: &TimeZone) -> String {
    format!("{:04}-{}", time.to_zoned(zone.clone()).year(), show(time, zone))
}
