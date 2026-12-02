//! Tests for bookmark saving and loading.

use super::*;

#[test]
fn set_get_remove_and_reload() {
    let f = std::env::temp_dir().join(format!("files-bm-{}/bookmarks", std::process::id()));
    let mut b = Bookmarks::load(Some(f.clone()));
    assert!(b.get('a').is_none());
    b.set('a', PathBuf::from("/tmp/a b")).unwrap();
    b.set('z', PathBuf::from("/x")).unwrap();
    let again = Bookmarks::load(Some(f.clone()));
    assert_eq!(again.get('a'), Some(Path::new("/tmp/a b")));
    assert_eq!(again.iter().map(|(k, _)| k).collect::<String>(), "az");
    assert!(b.remove('a').unwrap() && !b.remove('a').unwrap());
    assert!(Bookmarks::load(Some(f)).get('a').is_none());
}

#[test]
fn without_a_file_they_stay_in_memory() {
    let mut b = Bookmarks::load(None);
    b.set('q', PathBuf::from("/q")).unwrap();
    assert_eq!(b.get('q'), Some(Path::new("/q")));
}

/// A fresh per-test folder under the temp dir.
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("files-bm-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// A bookmarks file that exists but cannot be read is reported and never saved over.
#[test]
fn an_unreadable_file_is_reported_and_never_overwritten() {
    let d = dir("unreadable");

    // A directory where the file should be: reading it fails, and it is not a missing file.
    let f = d.join("bookmarks");
    fs::create_dir_all(&f).unwrap();

    let mut b = Bookmarks::load(Some(f.clone()));
    assert!(b.problem().is_some_and(|p| p.contains("cannot read")), "{:?}", b.problem());
    assert!(b.set('a', PathBuf::from("/a")).is_err());
    assert!(b.get('a').is_none());
    assert!(b.remove('a').is_err());
    assert!(f.is_dir(), "the unreadable path was left alone");
}

/// A missing file is simply an empty list, with nothing to report.
#[test]
fn a_missing_file_is_empty_without_a_problem() {
    let d = dir("missing");
    let b = Bookmarks::load(Some(d.join("none")));
    assert!(b.problem().is_none());
    assert_eq!(b.iter().count(), 0);
}

/// Lines that are not `key<TAB>path` are left out but counted, so the user can be told.
#[test]
fn invalid_lines_are_counted() {
    let d = dir("invalid");
    let f = d.join("bookmarks");
    fs::write(&f, "a\t/a\nno tab here\nab\t/two-char-key\n\nz\t/z\n").unwrap();

    let b = Bookmarks::load(Some(f));
    assert_eq!(b.iter().map(|(k, _)| k).collect::<String>(), "az");
    assert!(b.problem().is_some_and(|p| p.contains("skipped 2")), "{:?}", b.problem());
}
