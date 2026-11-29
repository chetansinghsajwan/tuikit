//! `tb`: the table editor (csv, tsv, psv).

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;
use tb::grid::Grid;

/// Table editor for csv, tsv and psv files.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The file to edit (created when saved if it does not exist).
    file: PathBuf,
}

/// Opens the table file and runs the editor. Failures exit with code 2.
fn main() -> ExitCode {
    app::main("tb", || {
        let cli = Cli::parse();
        Grid::open(&cli.file).map_err(|e| e.to_string())
    })
}
