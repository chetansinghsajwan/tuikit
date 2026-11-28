//! Finding text in a line. A search with no capital letter ignores case (smart case), one with a
//! capital matches it exactly.

use std::ops::Range;

/// The text being searched for and whether case counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    text: String,
    ignore_case: bool,
}

impl Search {
    /// A search for `text`; `None` when it is empty.
    pub fn new(text: &str) -> Option<Search> {
        if text.is_empty() {
            return None;
        }
        Some(Search { text: text.to_string(), ignore_case: !text.chars().any(char::is_uppercase) })
    }

    /// The text searched for, as typed.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether `line` has the text.
    pub fn is_match(&self, line: &str) -> bool {
        self.next_range(line, 0).is_some()
    }

    /// Where the text is in `line`, left to right, without overlaps (byte ranges).
    pub fn ranges(&self, line: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(range) = self.next_range(line, from) {
            from = range.end;
            found.push(range);
        }
        found
    }

    /// The first match that starts at or after byte `from`. Case is folded for ASCII only, which
    /// keeps every offset on a character boundary: a match never starts inside a character.
    fn next_range(&self, line: &str, from: usize) -> Option<Range<usize>> {
        let needle = self.text.as_bytes();
        let hay = line.as_bytes();
        if hay.len() < needle.len() {
            return None;
        }
        (from..=hay.len() - needle.len()).find_map(|at| {
            let window = &hay[at..at + needle.len()];
            let same = if self.ignore_case {
                window.eq_ignore_ascii_case(needle)
            } else {
                window == needle
            };
            same.then(|| at..at + needle.len())
        })
    }
}

/// Tests for searching.
#[cfg(test)]
mod tests;
