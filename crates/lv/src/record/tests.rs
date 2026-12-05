//! Tests for the parse.

use super::*;
use jiff::tz::TimeZone;

/// The seconds since the epoch of `text`, a stamp.
fn secs(text: &str) -> i64 {
    stamp::parse(text).expect("a stamp").as_second()
}

#[test]
fn a_tuikit_line_has_its_parts_taken_out_of_the_message() {
    let record = Record::parse("2026-12-04 12:33:25.510 WARN  fe::app: lv exited with status 2");
    assert_eq!(record.level, Level::Warn);
    assert_eq!(record.subject, "fe::app");
    assert_eq!(record.message, "lv exited with status 2");
    assert_eq!(record.time, stamp::parse("2026-12-04T12:33:25.510Z"));
}

#[test]
fn a_helix_line_has_its_parts_taken_out_of_the_message() {
    let record =
        Record::parse("2026-12-04T12:36:50.591 helix_lsp::transport [ERROR] server cancelled");
    assert_eq!(record.level, Level::Error);
    assert_eq!(record.subject, "helix_lsp::transport");
    assert_eq!(record.message, "server cancelled");
}

#[test]
fn a_stamp_and_a_level_without_a_subject_leave_the_rest_as_the_message() {
    let record = Record::parse("2026-11-29 12:00:00 ERROR failed to bind");
    assert_eq!((record.level, record.subject.as_str()), (Level::Error, ""));
    assert_eq!(record.message, "failed to bind");
}

#[test]
fn the_continuation_lines_stay_in_the_message() {
    let record =
        Record::parse("2026-12-04 12:00:00.000 ERROR app: boom\n    at main.rs:1\n    at lib.rs:2");
    assert_eq!(record.message, "boom\n    at main.rs:1\n    at lib.rs:2");
}

#[test]
fn a_json_line_gives_its_fields() {
    let record = Record::parse(
        r#"{"time":"2026-12-04T12:00:00Z","level":"warn","logger":"db","msg":"slow query"}"#,
    );
    assert_eq!(record.level, Level::Warn);
    assert_eq!((record.subject.as_str(), record.message.as_str()), ("db", "slow query"));
    assert_eq!(record.time.map(|t| t.as_second()), Some(secs("2026-12-04T12:00:00Z")));
}

#[test]
fn a_json_line_with_epoch_milliseconds_has_a_time() {
    let record = Record::parse(r#"{"ts":1764849600000,"level":30,"msg":"up"}"#);
    assert_eq!(record.time.map(|t| t.as_second()), Some(1_764_849_600));
    assert_eq!(record.level, Level::Info);
}

#[test]
fn a_json_line_without_a_message_keeps_the_whole_line() {
    let text = r#"{"level":"info","count":3}"#;
    assert_eq!(Record::parse(text).message, text);
}

#[test]
fn a_logfmt_line_gives_its_fields() {
    let record =
        Record::parse(r#"time=2026-12-04T12:00:00Z level=error msg="disk full" target=fs"#);
    assert_eq!(record.level, Level::Error);
    assert_eq!((record.subject.as_str(), record.message.as_str()), ("fs", "disk full"));
    assert!(record.time.is_some());
}

#[test]
fn a_plain_line_is_all_message() {
    let record = Record::parse("something happened");
    assert_eq!(
        record,
        Record {
            time: None,
            level: Level::Unknown,
            subject: String::new(),
            message: "something happened".into(),
        }
    );
}

#[test]
fn stamps_with_a_zone_or_a_fraction_are_read() {
    let utc = secs("2026-12-04T12:00:00Z");
    assert_eq!(secs("2026-12-04 12:00:00"), utc);
    assert_eq!(secs("2026-12-04T17:30:00+05:30"), utc);
    assert_eq!(secs("2026-12-04T17:30:00+0530"), utc);
    assert_eq!(secs("2026-12-04T07:00:00-05:00"), utc);
    let fraction = stamp::parse("2026-12-04T12:00:00.250Z").expect("a stamp");
    assert_eq!(fraction.subsec_nanosecond(), 250_000_000);
}

#[test]
fn what_is_not_a_stamp_is_not_read() {
    assert_eq!(stamp::leading("2026-13-04 12:00:00"), None);
    assert_eq!(stamp::leading("2026-12-04"), None);
    assert_eq!(stamp::leading("not a time"), None);
}

#[test]
fn a_time_is_shown_in_the_zone_given() {
    let time = stamp::parse("2026-12-04T12:00:00.123Z").expect("a stamp");
    assert_eq!(stamp::show(time, &TimeZone::UTC), "12-04 12:00:00.123");
    let kolkata = TimeZone::get("Asia/Kolkata").expect("the zone exists");
    assert_eq!(stamp::show(time, &kolkata), "12-04 17:30:00.123");
}

#[test]
fn in_a_timestamped_log_only_a_stamped_line_starts_a_record() {
    let stamped = "2026-12-04 12:00:00.000 INFO  app: up";
    assert!(starts_record(stamped, None));
    assert!(starts_record(stamped, Some(true)));
    assert!(!starts_record("}", Some(true)));
    assert!(!starts_record("    at main.rs:1", Some(true)));
    assert!(!starts_record("not indented, still a continuation", Some(true)));
}

#[test]
fn in_other_logs_an_indented_line_continues_and_any_other_starts() {
    assert!(starts_record("plain line", Some(false)));
    assert!(!starts_record("    at main.rs:1", Some(false)));
    assert!(!starts_record("\tat main.rs:1", Some(false)));
    assert!(starts_record(r#"{"msg":"x"}"#, Some(true)));
}
