//! Layout shared by every renderer that draws text in columns: word wrapping and bordered tables.

mod table;
mod wrap;

pub(crate) use table::{Table, grid_lines, table_lines};
pub(crate) use wrap::{clip, line_width, wrap_words};

use ratatui::style::Style;

/// Words with the style each is drawn in; the unit that text is wrapped by.
pub(crate) type Words = Vec<(String, Style)>;
