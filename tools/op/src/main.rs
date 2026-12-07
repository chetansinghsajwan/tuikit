//! `op`: opens paths the way a person expects. A text file opens in `$EDITOR`, anything else in
//! the system opener (`open` on macOS, `xdg-open` elsewhere); `--with` picks the command instead.
//! The same code opens files in `fe` and `gu`.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

/// Open files or folders: text in $EDITOR, anything else with the system opener.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    /// Open with this command instead (`code -w`); it gets the path as its last argument.
    #[arg(long, short)]
    with: Option<String>,

    /// The files or folders to open, one after the other.
    #[arg(required = true)]
    paths: Vec<PathBuf>,
}

/// Opens each path in turn. A path that fails to open is reported and the rest still open; the
/// exit code is 1 when any failed.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut failed = false;

    for path in &cli.paths {
        let result = match &cli.with {
            Some(command) => utils::open::with_command(command, path),
            None => utils::open::auto(path),
        };

        if let Err(e) = result {
            eprintln!("op: {e}");
            failed = true;
        }
    }

    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
