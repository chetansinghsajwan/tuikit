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

#[test]
fn a_span_is_given_to_the_precision_that_matters_at_its_size() {
    use std::time::Duration;
    assert_eq!(duration(Duration::from_millis(120)), "120ms");
    assert_eq!(duration(Duration::from_millis(3250)), "3.2s");
    assert_eq!(duration(Duration::from_secs(45)), "45s");
    assert_eq!(duration(Duration::from_secs(303)), "5m 3s");
    assert_eq!(duration(Duration::from_secs(300)), "5m");
    assert_eq!(duration(Duration::from_secs(7500)), "2h 5m");
    assert_eq!(duration(Duration::from_secs(3 * 86_400 + 4 * 3600)), "3d 4h");
}
