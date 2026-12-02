//! Tests for the time text.

use super::*;

#[test]
fn ages_are_rounded_down_to_the_biggest_unit() {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
        as i64;
    assert_eq!(ago(now), "now");
    assert_eq!(ago(now - 125), "2m ago");
    assert_eq!(ago(now - 3 * 3600 - 5), "3h ago");
    assert_eq!(ago(now - 2 * 86_400), "2d ago");
    assert_eq!(ago(now - 400 * 86_400), "1y ago");
    assert_eq!(ago(now + 100), "now", "the future is now");
}

#[test]
fn utc_is_a_date_and_a_time() {
    assert_eq!(utc(0), "1970-01-01 00:00");
    assert_eq!(utc(1_793_108_415), "2026-10-27 13:40");
    assert_eq!(utc(951_782_400 + 3600 * 5 + 60 * 7), "2000-02-29 05:07"); // leap day
}
