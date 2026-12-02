//! Tests for the log line and the level cycle.

use super::*;

#[test]
fn a_moment_is_written_as_its_utc_date_and_time() {
    assert_eq!(date_and_time(0), ("1970-01-01".to_string(), "00:00:00.000".to_string()));
    // 2026-11-30 12:34:56.789 UTC.
    assert_eq!(
        date_and_time(1_796_042_096_789),
        ("2026-11-30".to_string(), "12:34:56.789".to_string())
    );
    // A leap day.
    assert_eq!(date_and_time(1_709_164_800_000).0, "2024-02-29");
}

#[test]
fn a_line_has_the_time_the_level_the_target_and_one_line_of_message() {
    let line = format_line(0, log::Level::Warn, "app", "two\nlines");

    assert_eq!(line, "1970-01-01 00:00:00.000 WARN  app: two\\nlines");
}

#[test]
fn the_level_cycle_goes_quiet_to_noisy_and_around() {
    let mut level = LevelFilter::Error;
    let mut seen = Vec::new();
    for _ in 0..5 {
        level = after(level);
        seen.push(level);
    }

    assert_eq!(
        seen,
        [
            LevelFilter::Warn,
            LevelFilter::Info,
            LevelFilter::Debug,
            LevelFilter::Trace,
            LevelFilter::Error
        ]
    );
    assert_eq!(after(LevelFilter::Off), LevelFilter::Error);
}

#[test]
fn a_word_that_names_no_level_is_reported() {
    assert_eq!(parse_level("debug"), Ok(LevelFilter::Debug));
    assert_eq!(parse_level("WARN"), Ok(LevelFilter::Warn));

    let problem = parse_level("loud").unwrap_err();
    assert!(problem.contains("`loud` is not a log level"), "{problem}");
}
