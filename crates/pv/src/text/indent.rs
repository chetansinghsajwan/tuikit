//! Indentation of a file's lines, for the guides drawn through them.

use crate::syntax::TAB;

/// The indentation of every line of `text` in cells (a tab is one `TAB`), and the indent unit of the file for
/// the guides: the smallest indentation of two or more cells, 4 when there is none. A blank line takes the smaller
/// of its neighbors' indentation, so the guides run through it.
pub(super) fn indent_depths(text: &str) -> (Vec<usize>, usize) {
    let own: Vec<Option<usize>> = text
        .lines()
        .map(|l| {
            if l.trim().is_empty() {
                None
            } else {
                Some(
                    l.chars()
                        .take_while(|c| *c == ' ' || *c == '\t')
                        .map(|c| if c == '\t' { TAB.len() } else { 1 })
                        .sum(),
                )
            }
        })
        .collect();
    let unit =
        own.iter().take(400).flatten().copied().filter(|n| *n >= 2).min().unwrap_or(4).clamp(2, 8);
    (ui::components::tree::indent_levels(&own), unit)
}
