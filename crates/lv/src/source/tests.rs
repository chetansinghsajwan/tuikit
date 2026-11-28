//! Tests for the source.

use super::*;
use std::io::Write;
use std::path::PathBuf;

/// A file in the temp folder that is removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str, content: &str) -> Scratch {
        let path = std::env::temp_dir().join(format!("lv-test-{}-{name}", std::process::id()));
        std::fs::write(&path, content).expect("the temp folder is writable");
        Scratch(path)
    }

    fn append(&self, content: &str) {
        let mut file = std::fs::OpenOptions::new().append(true).open(&self.0).expect("exists");
        file.write_all(content.as_bytes()).expect("writable");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn lines_and_levels_are_indexed() {
    let file = Scratch::new("index", "INFO one\nERROR two\nplain three\n");
    let source = Source::file(&file.0).expect("opens");
    assert_eq!(source.len(), 3);
    assert_eq!(source.line(1), "ERROR two");
    assert_eq!(source.level(0), Level::Info);
    assert_eq!(source.level(1), Level::Error);
    assert_eq!(source.level(2), Level::Unknown);
}

#[test]
fn a_last_line_without_a_newline_counts_and_is_read() {
    let file = Scratch::new("tail", "INFO one\nWARN two");
    let source = Source::file(&file.0).expect("opens");
    assert_eq!(source.len(), 2);
    assert_eq!(source.line(1), "WARN two");
    assert_eq!(source.level(1), Level::Warn);
}

#[test]
fn a_line_being_written_is_finished_by_the_next_refresh() {
    let file = Scratch::new("partial", "INFO one\nER");
    let mut source = Source::file(&file.0).expect("opens");
    assert_eq!(source.len(), 2);
    file.append("ROR boom\nINFO next\n");
    assert_eq!(source.refresh(), Change::Grew);
    assert_eq!(source.len(), 3);
    assert_eq!(source.line(1), "ERROR boom");
    assert_eq!(source.level(1), Level::Error);
}

#[test]
fn a_shorter_file_is_indexed_again() {
    let file = Scratch::new("reset", "INFO one\nINFO two\nINFO three\n");
    let mut source = Source::file(&file.0).expect("opens");
    std::fs::write(&file.0, "WARN fresh\n").expect("writable");
    assert_eq!(source.refresh(), Change::Reset);
    assert_eq!(source.len(), 1);
    assert_eq!(source.line(0), "WARN fresh");
}

#[test]
fn nothing_added_is_no_change() {
    let file = Scratch::new("quiet", "INFO one\n");
    let mut source = Source::file(&file.0).expect("opens");
    assert_eq!(source.refresh(), Change::None);
}

#[test]
fn an_indented_line_takes_the_level_of_the_line_before() {
    let source = Source::from_lines(
        "t",
        vec!["ERROR boom".into(), "    at main.rs:1".into(), "INFO ok".into(), "  note".into()],
    );
    assert_eq!(source.level(1), Level::Error);
    assert_eq!(source.level(3), Level::Info);
}

#[test]
fn windows_line_endings_are_trimmed() {
    let file = Scratch::new("crlf", "INFO one\r\nINFO two\r\n");
    let source = Source::file(&file.0).expect("opens");
    assert_eq!(source.line(0), "INFO one");
}

#[test]
fn a_folder_is_not_a_source() {
    assert!(Source::file(&std::env::temp_dir()).is_err());
}
