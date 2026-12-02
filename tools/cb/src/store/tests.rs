//! Tests for the clipboard history store.

use super::*;

/// The file format round-trips, including multi-line text.
#[test]
fn history_round_trips() {
    let entries =
        vec![Entry { time: 1, text: "one".into() }, Entry { time: 2, text: "two\nlines".into() }];
    let (back, dropped) = parse(&serialize(&entries));
    assert_eq!(dropped, 0);
    assert_eq!(back.len(), 2);
    assert_eq!(back[1].text, "two\nlines");
    assert_eq!(back[1].time, 2);
}

/// A repeated copy moves to the newest place instead of being listed twice.
#[test]
fn push_dedups_and_moves_to_newest() {
    let mut e = Vec::new();
    push(&mut e, "a", 1);
    push(&mut e, "b", 2);
    push(&mut e, "a", 3);
    let texts: Vec<_> = e.iter().map(|x| x.text.as_str()).collect();
    assert_eq!(texts, ["b", "a"]);
}

/// Blank copies are not recorded.
#[test]
fn push_skips_blank() {
    let mut e = Vec::new();
    push(&mut e, "  \n", 1);
    assert!(e.is_empty());
}

/// The oldest entries go once the cap is passed.
#[test]
fn push_caps_the_history() {
    let mut e = Vec::new();
    for i in 0..MAX_ENTRIES + 5 {
        push(&mut e, &i.to_string(), 1);
    }
    assert_eq!(e.len(), MAX_ENTRIES);
    assert_eq!(e[0].text, "5");
}

/// Malformed records are dropped and counted, the good ones around them are kept.
#[test]
fn parse_counts_malformed_records() {
    let (entries, dropped) = parse("1\none\0no newline\0x\ntext\x003\nthree\0");
    let texts: Vec<_> = entries.iter().map(|e| e.text.as_str()).collect();
    assert_eq!(texts, ["one", "three"]);
    assert_eq!(dropped, 2);
}

/// A fresh per-test folder under the temp dir.
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cb-store-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// A missing history file is empty; one that exists but cannot be read is an error.
#[test]
fn only_a_missing_file_is_an_empty_history() {
    let d = dir("load");
    assert!(load_from(&d.join("none")).unwrap().is_empty());

    // A directory where the file should be: reading it fails with something other than NotFound.
    let err = load_from(&d).err().expect("an unreadable history must be an error");
    assert!(err.to_string().contains("cannot read"), "{err}");
}
