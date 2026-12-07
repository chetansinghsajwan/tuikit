//! `files`: the shared file browser. A library (tree model, key handling,
//! rendering through `ui`, git state from `git`, file operations) that
//! editors embed as a sidebar; a standalone binary can wrap it later.

/// Saved key-to-folder bookmarks.
pub mod bookmarks;

/// The browser's commands and their default keys.
pub mod keys;

/// File properties for the metadata panel and the size, time and permission cells of columns.
pub mod meta;

/// File operations behind the keys (create, rename, copy, move, trash, bulk rename).
pub mod ops;

/// The browser itself: tree state, key handling and drawing.
mod browser;

pub use browser::{Browser, BrowserOptions, Columns, Move, Outcome, Search};
pub use ops::ItemKind;
