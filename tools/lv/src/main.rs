//! `lv`: the log viewer.

use clap::Parser;
use lv::source::Source;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

/// Log viewer: follows a file or a pipe, colors levels, searches and filters by level.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The log file to open; without one, standard input is read.
    file: Option<PathBuf>,

    /// Start on the first line instead of the newest.
    #[arg(short, long)]
    top: bool,
}

/// Opens the viewer and runs it. Failures exit with code 2.
fn main() -> ExitCode {
    ui::app::main("lv", || {
        let cli = Cli::parse();
        let source = match &cli.file {
            Some(path) => Source::file(path).map_err(|e| format!("{}: {e}", path.display()))?,
            None if std::io::stdin().is_terminal() => {
                return Err("give a log file, or pipe a log into lv".to_string());
            }
            None => Source::stdin(),
        };
        let mut viewer = lv::viewer::Viewer::new(source, cli.top);
        ui::app::AppRunner::new("lv")
            .commands(lv::keys::commands())
            .groups(lv::keys::GROUPS)
            .run(&mut viewer)
            .map(|()| 0)
            .map_err(|e| e.to_string())
    })
}
