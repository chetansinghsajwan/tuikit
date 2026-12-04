//! `lv`: the log viewer.

use clap::Parser;
use lv::viewer::Viewer;
use std::path::PathBuf;
use std::process::ExitCode;

/// Log viewer: follows a file or a pipe, colors levels, searches and filters by level.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    /// The log file to open; without one, standard input is read.
    file: Option<PathBuf>,

    /// Start on the first line instead of the newest.
    #[arg(short, long)]
    top: bool,
}

/// Opens the viewer and runs it. Failures exit with code 2.
fn main() -> ExitCode {
    let cli = Cli::parse();
    app::main::<Viewer>("lv", lv::viewer::Options { file: cli.file, top: cli.top })
}
