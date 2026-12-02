//! `pv`: preview renderer. The library returns ratatui lines so other tools can embed previews
//! in-process; the CLI prints the same lines as ANSI.
//!
//! One function makes every preview: [`preview`] takes a [`Source`] (a file, a folder, a buffer, a
//! commit, a diff), the room in [`Options`] and the [`View`] switches of the pane, and returns a
//! [`Preview`] (the lines, and for a patch where its files and hunks start). The helpers that draw
//! part of a screen live in their own modules: [`markdown`], [`diff`], [`syntax`], [`git`], [`ansi`].

pub mod ansi;
mod commit;
pub mod diff;
mod dir;
pub mod git;
mod layout;
pub mod markdown;
mod media;
mod pdf;
mod source;
pub mod syntax;
mod tabular;
mod text;
mod view;

pub use source::{Preview, Source, preview};
pub use view::View;

use std::io;

/// The most lines of a file preview a pane scrolls through: pass it as `Options::height` for a preview
/// that scrolls (a file), and the pane height for one fitted to the pane (a folder).
pub const SCROLLABLE_LINES: u16 = 2000;

/// What a preview is asked for: the room it has, whether to show git, and the line to focus.
#[derive(Debug, Clone)]
pub struct Options {
    /// Preview width in cells (right-aligns directory metadata, pads row tints). `None` = unknown.
    pub width: Option<u16>,

    /// Visible rows. Rendering stops after this many lines. `None` = no limit.
    pub height: Option<u16>,

    /// Git status colors and signs.
    pub git: bool,

    /// 1-based line to bring into view and highlight (text files). The window
    /// is centered on it when it does not fit in `height`.
    pub focus: Option<u32>,
}

impl Options {
    /// The rows a preview may take: `height`, or `unlimited` when the caller gave none.
    pub(crate) fn height_or(&self, unlimited: usize) -> usize {
        self.height.map_or(unlimited, usize::from)
    }
}

impl Default for Options {
    fn default() -> Self {
        Options { width: None, height: None, git: true, focus: None }
    }
}

/// Why a preview could not be made.
#[derive(Debug)]
pub enum Error {
    Io(io::Error),

    /// Not a regular file or directory.
    NotFound,

    /// Binary or otherwise unrenderable content.
    Unsupported(String),
}

impl From<git_core::Error> for Error {
    fn from(e: git_core::Error) -> Self {
        Error::Unsupported(e.to_string())
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::NotFound => write!(f, "not a file or directory"),
            Error::Unsupported(w) => write!(f, "unsupported file type ({w})"),
        }
    }
}

#[cfg(test)]
mod tests;
