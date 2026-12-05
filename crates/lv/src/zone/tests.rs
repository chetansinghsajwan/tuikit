//! Tests for the zone.

use super::*;

#[test]
fn a_zone_is_named_by_word_offset_or_database_name() {
    assert_eq!(parse("utc").map(|z| name(&z)), Ok("UTC".to_string()));
    assert_eq!(parse("Asia/Kolkata").map(|z| name(&z)), Ok("Asia/Kolkata".to_string()));
    let time: jiff::Timestamp = "2026-12-04T12:00:00Z".parse().unwrap();
    for (text, hour, minute) in [("+05:30", 17, 30), ("-0800", 4, 0), ("+5", 17, 0)] {
        let at = time.to_zoned(parse(text).expect("an offset"));
        assert_eq!((at.hour(), at.minute()), (hour, minute), "{text}");
    }
}

#[test]
fn local_is_the_system_zone_and_a_wrong_name_says_so() {
    assert!(parse("local").is_ok());
    assert!(parse("Mars/Olympus").is_err_and(|e| e.contains("Mars/Olympus")));
    assert!(parse("+99:99").is_err());
}
