//! The zone times are shown in: the system's by default, or one the user names.

use jiff::tz::{Offset, TimeZone};

/// The zone `text` names: `local` (the system's), `utc`, a fixed offset (`+05:30`) or a name of the
/// time zone database (`Asia/Kolkata`).
pub fn parse(text: &str) -> Result<TimeZone, String> {
    let text = text.trim();
    match text.to_ascii_lowercase().as_str() {
        "local" | "system" => return Ok(TimeZone::system()),
        "utc" | "z" => return Ok(TimeZone::UTC),
        _ => {}
    }
    if let Some(offset) = fixed(text) {
        return Ok(TimeZone::fixed(offset));
    }
    TimeZone::get(text)
        .map_err(|_| format!("{text} is not a time zone (try Asia/Kolkata, +05:30, utc)"))
}

/// What the zone is called on screen.
pub fn name(zone: &TimeZone) -> String {
    zone.iana_name().map_or_else(|| "fixed offset".to_string(), str::to_string)
}

/// A `+05:30`, `-0800` or `+5` offset.
fn fixed(text: &str) -> Option<Offset> {
    let (sign, rest) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => return None,
    };
    let digits: String = rest.chars().filter(|c| *c != ':').collect();
    if digits.is_empty() || digits.len() > 4 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (hours, minutes) = match digits.len() {
        1 | 2 => (digits.parse::<i32>().ok()?, 0),
        3 => (digits[..1].parse::<i32>().ok()?, digits[1..].parse::<i32>().ok()?),
        _ => (digits[..2].parse::<i32>().ok()?, digits[2..].parse::<i32>().ok()?),
    };
    Offset::from_seconds(sign * (hours * 3600 + minutes * 60)).ok()
}

/// Tests for the zone.
#[cfg(test)]
mod tests;
