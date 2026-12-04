//! Tests for the recent-commands history.

use super::*;

/// A fresh history file path unique to this test, with nothing in it yet.
fn file(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("app-recent-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d.join("state/files")
}

#[test]
fn the_newest_comes_first_and_repeats_move_up() {
    let f = file("order");
    assert!(load_from(&f).is_empty());
    record_to(&f, "a");
    record_to(&f, "b");
    record_to(&f, "a");
    assert_eq!(load_from(&f), vec!["a", "b"]);
}

#[test]
fn each_tool_has_a_history_file_of_its_own() {
    let dir = file("tools").parent().unwrap().to_path_buf();
    let (files, git) = (dir.join("files"), dir.join("git"));
    record_to(&files, "a");
    record_to(&git, "x");
    assert_eq!(load_from(&files), vec!["a"]);
    assert_eq!(load_from(&git), vec!["x"]);
}

#[test]
fn only_the_newest_few_are_kept() {
    let f = file("cap");
    for i in 0..30 {
        record_to(&f, &format!("id{i}"));
    }
    let got = load_from(&f);
    assert_eq!(got.len(), KEPT);
    assert_eq!((got[0].as_str(), got[KEPT - 1].as_str()), ("id29", "id10"));
}

#[test]
fn order_puts_recents_first_and_ignores_unknown_ids() {
    let items = vec!["new", "rename", "delete", "paste"];
    let recent = vec!["paste".to_string(), "gone".to_string(), "new".to_string()];
    assert_eq!(order(items, &recent, |s| s), vec!["paste", "new", "rename", "delete"]);
}

#[test]
fn blank_lines_in_the_file_are_no_history() {
    let f = file("blank");
    fs::create_dir_all(f.parent().unwrap()).unwrap();
    fs::write(&f, "\nok\n\n").unwrap();
    assert_eq!(load_from(&f), vec!["ok"]);
}

#[test]
fn an_unreadable_history_is_not_written_over() {
    let f = file("unreadable");
    // A directory where the file should be: it exists, but reading it fails.
    fs::create_dir_all(&f).unwrap();

    assert!(read(&f).is_err());
    assert!(load_from(&f).is_empty());

    record_to(&f, "a");
    assert!(f.is_dir(), "the unreadable history was left alone");
}

#[test]
fn a_missing_file_reads_as_empty() {
    let f = file("missing");
    assert_eq!(read(&f).unwrap(), Vec::<String>::new());
}

#[test]
fn a_tool_name_that_is_not_a_plain_file_name_has_no_history() {
    for name in ["", ".hidden", "a/b", "a\\b", "../x"] {
        assert_eq!(path(name), None, "{name:?}");
    }
}
