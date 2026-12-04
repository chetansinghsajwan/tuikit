//! Directory tree, drawn with the common file row (`ui::components::tree::file_row`): everything when it fits (down to four levels), else two entries
//! per folder with a `… N more` marker, as deep as the room allows. A folder that
//! holds one folder reads as one row (`a/b/c`); empty folders go last and several in
//! a row become one `· N empty folders` line. Right column: permissions + age.

mod entry;
mod list;
mod row;
mod tree;

pub(crate) use list::list;
pub(crate) use tree::render;
