//! Tests for level detection.

use super::*;

#[test]
fn json_lines_name_their_level() {
    assert_eq!(detect(r#"{"ts":1,"level":"warn","msg":"slow"}"#), Level::Warn);
    assert_eq!(detect(r#"{"severity": "ERROR","msg":"x"}"#), Level::Error);
}

#[test]
fn pino_numbers_map_to_levels() {
    assert_eq!(detect(r#"{"level":30,"msg":"up"}"#), Level::Info);
    assert_eq!(detect(r#"{"level":60}"#), Level::Fatal);
    assert_eq!(detect(r#"{"level":35}"#), Level::Unknown);
}

#[test]
fn logfmt_names_its_level() {
    assert_eq!(detect("ts=1 level=debug msg=hi"), Level::Debug);
}

#[test]
fn plain_lines_use_an_upper_case_word() {
    assert_eq!(detect("2026-11-29 12:00:00 ERROR failed to bind"), Level::Error);
    assert_eq!(detect("[WARNING] disk almost full"), Level::Warn);
}

#[test]
fn lower_case_prose_is_not_a_level() {
    assert_eq!(detect("see info about the error below"), Level::Unknown);
}

#[test]
fn a_key_that_only_ends_in_level_is_not_the_level() {
    assert_eq!(detect(r#"{"loglevel":"error"}"#), Level::Unknown);
    assert_eq!(detect(r#"{"levelname":"INFO"}"#), Level::Info);
}

#[test]
fn a_cut_inside_a_character_does_not_panic() {
    let line = "é".repeat(HEAD);
    assert_eq!(detect(&line), Level::Unknown);
}

#[test]
fn the_filter_cycles_through_the_levels_and_back_to_all() {
    let mut level = Level::Unknown;
    let mut seen = Vec::new();
    for _ in 0..5 {
        level = level.next_filter();
        seen.push(level);
    }
    assert_eq!(seen, [Level::Debug, Level::Info, Level::Warn, Level::Error, Level::Unknown]);
}
