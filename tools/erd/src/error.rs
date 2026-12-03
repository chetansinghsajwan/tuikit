//! What can go wrong while drawing the diagrams.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// A failure of the generator, with the file or program it happened on.
#[derive(Debug)]
pub(crate) enum Error {
    /// A file or folder could not be read or written.
    Io { path: PathBuf, source: io::Error },

    /// A source file is not valid Rust.
    Parse { path: PathBuf, source: syn::Error },

    /// A `Cargo.toml` is not valid TOML.
    Manifest { path: PathBuf, source: toml::de::Error },

    /// Graphviz (`dot`) could not be started.
    DotMissing(io::Error),

    /// Graphviz ran and refused the graph.
    DotFailed(String),
}

impl Error {
    /// An I/O failure on `path`.
    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Error::Io { path: path.into(), source }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Error::Parse { path, source } => write!(f, "{}: {source}", path.display()),
            Error::Manifest { path, source } => write!(f, "{}: {source}", path.display()),
            Error::DotMissing(source) => {
                write!(f, "cannot run Graphviz (`dot`), is it installed? {source}")
            }
            Error::DotFailed(message) => write!(f, "Graphviz failed: {message}"),
        }
    }
}

impl std::error::Error for Error {}
