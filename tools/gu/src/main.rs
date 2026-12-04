//! The `gu` binary: opens the repository and runs `gu::App` on the shared app runner.

use clap::Parser;
use gu::App;
use std::path::PathBuf;
use std::process::ExitCode;

/// A multi-pane git screen: files, branches, commits and stashes with their diffs.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    /// A path inside the repository (default: the current directory).
    dir: Option<PathBuf>,
}

/// Opens the repository and runs the app. It exits with 0 on a normal quit, and with 2 on an
/// error or when `dir` is no repository.
fn main() -> ExitCode {
    app::main::<App>("gu", Cli::parse().dir)
}
