//! The log viewer: a file or a pipe shown as rows, one per log, with its serial number, time,
//! colored level and subject, followed as it grows, searched and filtered by level. `record` splits
//! a log into its parts, `level` tells a log's level, `search` finds text in it, `source` reads the
//! logs, `keys` lists the commands and `viewer` is the screen the shared app runner hosts.

/// The commands and their default keys.
pub mod keys;

/// Log levels and how a log tells its own.
pub mod level;

/// What a log says: its time, level, subject and message.
pub mod record;

/// The relative time column.
pub mod relative;

/// Finding text in a line.
pub mod search;

/// Where the logs come from: a file that grows or a pipe.
pub mod source;

/// The screen: the rows, the prompt and the footer.
pub mod viewer;

/// The zone times are shown in.
pub mod zone;
