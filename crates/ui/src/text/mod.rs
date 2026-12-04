//! Text rules every tool shares: fitting text in a box, and jumping between the runs of letters and
//! digits in it.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// `text` cut to at most `width` cells, with a `…` marking the cut. The one rule for text that does not fit:
/// the name (of a file, a folder, a ref) is the part that shrinks, so what sits beside it stays where it is.
/// Counts cells, not chars, so wide characters can not push the columns out of line.
pub fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let (mut out, mut used) = (String::new(), 0);
    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if used + w > width - 1 {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

/// Whether `ch` is part of a run of letters and digits. Underscores and everything else separate
/// runs, unlike in a word.
fn is_alnum(ch: char) -> bool {
    ch.is_alphanumeric()
}

/// The start of the next run of letters and digits after `cursor` (a char index) in `text`,
/// skipping punctuation and whitespace; the end of the text when no run is left. In `ui::app::main`
/// from `u` it is `a`, then `m`.
pub fn next_alnum_start(text: &str, cursor: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut at = cursor.min(chars.len());

    while at < chars.len() && is_alnum(chars[at]) {
        at += 1;
    }
    while at < chars.len() && !is_alnum(chars[at]) {
        at += 1;
    }

    at
}

/// The start of the run of letters and digits `cursor` (a char index) is in when it is not at its
/// start, else of the run before it; the start of the text when no run is left.
pub fn prev_alnum_start(text: &str, cursor: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut at = cursor.min(chars.len());

    while at > 0 && !is_alnum(chars[at - 1]) {
        at -= 1;
    }
    while at > 0 && is_alnum(chars[at - 1]) {
        at -= 1;
    }

    at
}

#[cfg(test)]
mod tests;
