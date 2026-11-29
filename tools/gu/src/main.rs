//! The `gu` binary: opens the repository and runs `gu::App` on the shared app runner.

use clap::Parser;
use gu::App;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

/// A multi-pane git screen: files, branches, commits and stashes with their diffs.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// A path inside the repository (default: the current directory).
    dir: Option<PathBuf>,
}

/// Opens the repository and runs the app. It exits with 0 on a normal quit, and with 2 on an
/// error or when `dir` is no repository.
fn main() -> ExitCode {
    app::main("gu", || {
        let dir = Cli::parse().dir.map(Ok).unwrap_or_else(std::env::current_dir)?;
        App::new(&dir)
            .ok_or_else(|| io::Error::other(format!("not a git repository: {}", dir.display())))
    })
}
