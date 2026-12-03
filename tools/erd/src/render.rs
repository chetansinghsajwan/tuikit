//! Writing a graph to a file: as Graphviz text, or drawn by `dot` as a picture.

use crate::error::Error;
use clap::ValueEnum;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What the diagrams are written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum Format {
    /// The Graphviz text. Needs no Graphviz installed.
    Dot,

    /// A vector picture, for the docs.
    Svg,

    /// A bitmap, for a quick look.
    Png,
}

impl Format {
    /// The file extension, which is also the name of the Graphviz output type.
    pub(crate) fn extension(self) -> &'static str {
        match self {
            Format::Dot => "dot",
            Format::Svg => "svg",
            Format::Png => "png",
        }
    }
}

/// Writes the graph `dot_text` as `<name>.<extension>` in `out_dir` and returns that path.
pub(crate) fn write(
    out_dir: &Path,
    name: &str,
    dot_text: &str,
    format: Format,
) -> Result<PathBuf, Error> {
    let dot_path = out_dir.join(format!("{name}.dot"));
    fs::write(&dot_path, dot_text).map_err(|source| Error::io(&dot_path, source))?;

    if format == Format::Dot {
        return Ok(dot_path);
    }

    let picture = out_dir.join(format!("{name}.{}", format.extension()));
    let output = Command::new("dot")
        .arg(format!("-T{}", format.extension()))
        .arg(&dot_path)
        .arg("-o")
        .arg(&picture)
        .output()
        .map_err(|source| match source.kind() {
            io::ErrorKind::NotFound => Error::DotMissing(source),
            _ => Error::io("dot", source),
        })?;

    if !output.status.success() {
        return Err(Error::DotFailed(String::from_utf8_lossy(&output.stderr).trim().to_string()));
    }

    // The text was only the input of `dot`; the picture is what is published.
    fs::remove_file(&dot_path).map_err(|source| Error::io(&dot_path, source))?;

    if format == Format::Svg {
        use_page_font(&picture)?;
    }

    Ok(picture)
}

/// The font Graphviz measures the labels with (`Courier`, which it knows) and the one the page
/// draws them in. Both are 0.6 em wide per character, so the boxes still fit the text.
const MEASURED_FONT: &str = "font-family=\"Courier,monospace\"";
const PAGE_FONT: &str = "font-family=\"JetBrainsMono Nerd Font,ui-monospace,monospace\"";

/// Rewrites the font of the labels in the SVG at `path` to the page's code font.
pub(crate) fn use_page_font(path: &Path) -> Result<(), Error> {
    let text = fs::read_to_string(path).map_err(|source| Error::io(path, source))?;
    fs::write(path, text.replace(MEASURED_FONT, PAGE_FONT))
        .map_err(|source| Error::io(path, source))
}
