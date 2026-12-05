//! Tests for fitting text in a box and for jumping between runs of letters and digits.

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

#[test]
fn jumps_skip_everything_but_letters_and_digits() {
    let text = "ui::app::main  snake_case, x2 next";
    let mut forward = vec![0];
    while let Some(&at) = forward.last() {
        let next = next_alnum_start(text, at);
        if next == at {
            break;
        }
        forward.push(next);
    }
    // ui, app, main, snake, case, x2, next, then the end of the text
    assert_eq!(forward, [0, 4, 9, 15, 21, 27, 30, 34]);

    let mut backward = vec![34];
    while let Some(&at) = backward.last() {
        let prev = prev_alnum_start(text, at);
        if prev == at {
            break;
        }
        backward.push(prev);
    }
    assert_eq!(backward, [34, 30, 27, 21, 15, 9, 4, 0]);
}

#[test]
fn a_jump_from_inside_a_run_goes_to_its_edge() {
    let text = "one two three";
    assert_eq!(next_alnum_start(text, 1), 4);
    assert_eq!(prev_alnum_start(text, 6), 4);
    assert_eq!(next_alnum_start(text, 13), 13);
    assert_eq!(prev_alnum_start(text, 0), 0);
}

#[test]
fn jumps_count_chars_not_bytes() {
    let text = "日本 語";
    assert_eq!(next_alnum_start(text, 0), 3);
    assert_eq!(prev_alnum_start(text, 3), 0);
}

#[test]
fn wrap_breaks_at_blanks_and_keeps_the_line_breaks_and_the_indent() {
    assert_eq!(wrap("one two three", 7), ["one two", "three"]);
    assert_eq!(wrap("one\n  two", 20), ["one", "  two"]);
    assert_eq!(wrap("a\tb", 20), ["a    b"]);
    assert_eq!(wrap("", 5), [""]);
}

#[test]
fn wrap_cuts_a_word_wider_than_the_line_and_counts_cells() {
    assert_eq!(wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(wrap("日本語日本語", 6), ["日本語", "日本語"]);
    assert_eq!(wrap("x", 0), ["x"]);
}
