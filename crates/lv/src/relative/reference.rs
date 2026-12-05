//! Reading the time the user types as the reference of the relative column, and as the place to go
//! to.

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};

/// The moment `text` names, for a time typed by the user. `zone` is the zone the times on screen
/// are in, which is the one the user means; `now` is the moment of typing.
///
/// TODO(human): the baseline reads only a full date and time (`2026-12-04 12:30:15`). Decide which
/// shorter forms people will type and add them: a time of today (`12:30`, `12:30:15`), a time ago
/// (`5m ago`, `2h`), or a time after the first log. Return `None` for what is not a time.
pub fn parse_reference(text: &str, zone: &TimeZone, now: Timestamp) -> Option<Timestamp> {
    let _ = now;
    let date_time: DateTime = text.trim().parse().ok()?;
    let at: Zoned = date_time.to_zoned(zone.clone()).ok()?;
    Some(at.timestamp())
}
