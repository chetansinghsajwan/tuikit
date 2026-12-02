//! `pv <path>`: prints a colored preview of a file to stdout, for file managers and shell use.
//! `pv --name <file> -` previews standard input as that file would look (the name only picks the
//! syntax), and `pv --diff` draws a unified diff from standard input (a git pager).

use clap::Parser;
use pv::{Config, Options, preview, preview_text, preview_unified, to_ansi};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use ui::exit::Exit;

/// What to preview and how.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The file to preview, or `-` for standard input.
    #[arg(required_unless_present = "diff", conflicts_with = "diff")]
    path: Option<PathBuf>,

    /// Draw a unified diff read from standard input, as a git pager.
    #[arg(long)]
    diff: bool,

    /// With `-`, the file name standard input stands for; the name only picks the syntax.
    #[arg(long, value_name = "FILE")]
    name: Option<PathBuf>,

    /// Leave the git state out.
    #[arg(long)]
    no_git: bool,

    /// Show tables as their source text.
    #[arg(long)]
    raw: bool,
}

/// Reads a number from an environment variable, or `None` when unset or not a number.
fn env_num(name: &str) -> Option<u16> {
    std::env::var(name).ok()?.parse().ok()
}

/// The room for a preview: `$w` and `$h` (a preview pane), else, for a diff, the terminal's width (its
/// output is a pipe to a pager).
fn size(terminal_width: bool) -> (Option<u16>, Option<u16>) {
    let width = env_num("w").or_else(|| {
        terminal_width.then(|| ratatui::crossterm::terminal::size().ok().map(|(w, _)| w)).flatten()
    });
    (width, env_num("h"))
}

fn read_stdin() -> Vec<u8> {
    let mut buf = Vec::new();
    // A read error leaves what came in so far, which is still worth drawing.
    if let Err(e) = std::io::stdin().lock().read_to_end(&mut buf) {
        eprintln!("pv: reading stdin failed: {e}");
    }
    buf
}

/// Reads the flags and the path, renders the preview and prints it as ANSI text. Exit code 2 on a
/// usage error or when the preview fails.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let config = Config::load().unwrap_or_else(|e| {
        eprintln!("pv: {e}");
        Config::default()
    });
    let git = config.git && !cli.no_git;

    if cli.raw {
        pv::set_raw_tables(true);
    }

    let theme = ui::Theme::load();
    let cx = &ui::Context::new(&theme);

    if cli.diff {
        let (width, height) = size(true);
        let opts = Options { width, height, git, focus: None };
        let text = String::from_utf8_lossy(&read_stdin()).into_owned();
        print!("{}", to_ansi(&preview_unified(&text, cx, &opts)));
        return Exit::Done.into();
    }

    let Some(path) = cli.path else {
        return Exit::Failed.into();
    };

    if path.as_os_str() == "-" {
        let (width, height) = size(false);
        let opts = Options { width, height, git: false, focus: None };
        let name = cli.name.unwrap_or_else(|| PathBuf::from("stdin"));
        return match preview_text(&name, &read_stdin(), cx, &opts) {
            Ok(lines) => {
                print!("{}", to_ansi(&lines));
                Exit::Done.into()
            }
            Err(e) => {
                eprintln!("pv: stdin: {e}");
                Exit::Failed.into()
            }
        };
    }

    // yazi's piper sets $w and $h to the preview pane size.
    let (width, height) = size(false);
    let opts = Options { width, height, git, focus: None };
    match preview(&path, cx, &opts) {
        Ok(lines) => {
            print!("{}", to_ansi(&lines));
            Exit::Done.into()
        }
        Err(e) => {
            eprintln!("pv: {}: {e}", path.display());
            Exit::Failed.into()
        }
    }
}
