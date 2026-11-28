//! Tests for searching.

use super::*;

#[test]
fn an_empty_search_is_no_search() {
    assert_eq!(Search::new(""), None);
}

#[test]
fn lower_case_ignores_case_and_a_capital_matches_exactly() {
    let loose = Search::new("error").expect("not empty");
    assert!(loose.is_match("an ERROR happened"));
    let exact = Search::new("Error").expect("not empty");
    assert!(!exact.is_match("an ERROR happened"));
    assert!(exact.is_match("an Error happened"));
}

#[test]
fn ranges_are_every_match_in_order() {
    let search = Search::new("ab").expect("not empty");
    assert_eq!(search.ranges("ab xab abab"), vec![0..2, 4..6, 7..9, 9..11]);
}

#[test]
fn matches_start_on_character_boundaries() {
    let search = Search::new("é").expect("not empty");
    let line = "aéb";
    for range in search.ranges(line) {
        assert!(line.is_char_boundary(range.start) && line.is_char_boundary(range.end));
    }
}
