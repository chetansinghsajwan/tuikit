//! The log viewer: a file or a pipe shown as rows with a colored level, followed as it grows,
//! searched and filtered by level. `level` tells a line's level, `search` finds text in it,
//! `source` reads the lines, `keys` lists the commands and `viewer` is the screen the shared app
//! runner hosts.

/// The commands and their default keys.
pub mod keys;

/// Log levels and how a line tells its own.
pub mod level;

/// Finding text in a line.
pub mod search;

/// Where the lines come from: a file that grows or a pipe.
pub mod source;

/// The screen: the rows, the prompt and the footer.
pub mod viewer;
