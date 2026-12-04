//! The `cb` binary: the clipboard command and its history. `cb copy` and `cb paste` are the
//! clipboard for the editor and the shell, `cb watch` records every text copy, `cb` browses the
//! history and puts the chosen entry back on the clipboard. It is its own tool, with its own
//! store, so it works wherever a clipboard backend does (Wayland, WSLg, X11, macOS) and does not
//! depend on a desktop session starting a recorder.

mod backend;
mod browse;
mod record;
mod store;

use clap::{Parser, Subcommand};
use pick::PickApp;
use std::process::ExitCode;

/// Browse the clipboard history; Enter copies the entry, ctrl-x deletes it.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,

    /// Initial query.
    #[arg(long, short, default_value = "")]
    query: String,
}

/// What `cb` can do besides browsing.
#[derive(Subcommand)]
enum Cmd {
    /// Record every text copy until stopped (run it as a service).
    Watch,

    /// Record the text on stdin as the newest entry.
    Store,

    /// Copy the text on stdin to the clipboard and record it in the history.
    Copy {
        /// Do not record the text (for secrets).
        #[arg(long)]
        no_record: bool,
    },

    /// Print the clipboard text.
    Paste,
}

/// Parses the command line and runs the chosen command.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let backend = backend::detect();
    let result = match cli.command {
        Some(Cmd::Watch) => record::watch(backend),
        Some(Cmd::Store) => record::store(),
        Some(Cmd::Copy { no_record }) => record::copy(&*backend, !no_record),
        Some(Cmd::Paste) => record::paste(&*backend).map_err(std::io::Error::other),
        None => {
            let args = browse::Args { query: cli.query, backend: backend.into() };
            return app::main::<PickApp<browse::Browse>>("cb", args);
        }
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("cb: {e}");
            app::exit::Exit::Failed.into()
        }
    }
}
