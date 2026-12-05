//! Tests for the relative text.

use super::*;
use jiff::tz::TimeZone;

fn time(text: &str) -> Timestamp {
    text.parse().expect("a time")
}

#[test]
fn relative_to_now_counts_the_age() {
    let now = time("2026-12-04T12:00:00Z");
    assert_eq!(Relative::Now.text(time("2026-12-04T11:55:00Z"), None, now), "5m ago");
    assert_eq!(Relative::Now.text(time("2026-12-04T11:59:59.500Z"), None, now), "now");
    assert_eq!(Relative::Now.text(time("2026-12-04T12:00:03Z"), None, now), "in 3.0s");
}

#[test]
fn relative_to_the_previous_log_counts_the_gap_and_the_first_has_none() {
    let now = time("2026-12-04T12:00:00Z");
    let (first, second) = (time("2026-12-04T11:00:00Z"), time("2026-12-04T11:00:00.120Z"));
    assert_eq!(Relative::Previous.text(second, Some(first), now), "+120ms");
    assert_eq!(Relative::Previous.text(first, None, now), "");
    assert_eq!(Relative::Previous.text(first, Some(second), now), "-120ms");
}

#[test]
fn relative_to_a_time_is_signed() {
    let now = time("2026-12-04T12:00:00Z");
    let at = Relative::At(time("2026-12-04T11:00:00Z"));
    assert_eq!(at.text(time("2026-12-04T11:00:03.250Z"), None, now), "+3.2s");
    assert_eq!(at.text(time("2026-12-04T10:00:00Z"), None, now), "-1h");
}

#[test]
fn a_full_date_and_time_is_read_in_the_zone_of_the_screen() {
    let now = time("2026-12-04T12:00:00Z");
    let kolkata = TimeZone::get("Asia/Kolkata").expect("the zone exists");
    assert_eq!(
        parse_reference("2026-12-04 17:30:00", &kolkata, now),
        Some(time("2026-12-04T12:00:00Z"))
    );
    assert_eq!(parse_reference("soon", &kolkata, now), None);
}
