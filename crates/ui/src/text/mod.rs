//! Fitting text in a box: the one rule for text that does not fit.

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

#[cfg(test)]
mod tests;
