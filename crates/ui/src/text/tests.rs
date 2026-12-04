//! Tests for fitting text in a box.

use super::*;

#[test]
fn text_that_fits_is_left_alone() {
    assert_eq!(fit("abc", 5), "abc");
    assert_eq!(fit("abcd", 4), "abcd");
    assert_eq!(fit("", 0), "");
}

#[test]
fn text_that_does_not_fit_ends_in_dots_within_the_width() {
    assert_eq!(fit("abcdef", 4), "abc…");
    assert_eq!(fit("abc", 1), "…");
    assert_eq!(fit("abc", 0), "");
}

#[test]
fn wide_characters_count_two_cells() {
    // `日本語` is six cells; four leave room for one wide character and the dots.
    assert_eq!(fit("日本語", 4), "日…");
    assert_eq!(fit("日本語", 6), "日本語");
}
