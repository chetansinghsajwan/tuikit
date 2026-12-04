//! The `pick` binary: reads candidates from stdin or a built-in source, shows the picker on the
//! //! terminal and prints the selection to stdout.

use app::exit::Exit;
use clap::Parser;
use pick::source::GitSource;
use pick::{Action, Mode, PickApp, PickTool, Picker, PickerOptions, source};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

/// Fuzzy picker. Candidates come from stdin or `--files`; the selection is
/// printed to stdout, one per line.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    /// Pick from the files under DIR (default: current directory).
    #[arg(long, value_name = "DIR", num_args = 0..=1, default_missing_value = ".")]
    files: Option<PathBuf>,

    /// Search file contents under DIR (default: current directory). The query is a
    /// regex; results print as `path:line:col:text`.
    #[arg(long, value_name = "DIR", num_args = 0..=1, default_missing_value = ".", conflicts_with = "files")]
    grep: Option<PathBuf>,

    /// List git objects of the repository in the current directory: refs
    /// (branches and tags), commits from HEAD, or stashes. Prints the ref name,
    /// the full commit hash, or `stash@{n}`.
    #[arg(long, value_name = "WHAT", conflicts_with_all = ["files", "grep", "paths"])]
    git: Option<GitWhat>,

    /// Treat stdin lines as paths (preview, git state) relative to DIR.
    #[arg(long, value_name = "DIR")]
    paths: Option<PathBuf>,

    /// With `--files`, include folders too (marked with a trailing `/`).
    #[arg(long)]
    dirs: bool,

    /// With `--files`, go at most this many folder levels down (1: only DIR itself).
    #[arg(long, value_name = "N", requires = "files")]
    max_depth: Option<usize>,

    /// With `--files`, list only folders (marked with a trailing `/`).
    #[arg(long, requires = "files", conflicts_with = "dirs")]
    only_dirs: bool,

    /// Title of the list pane.
    #[arg(long)]
    title: Option<String>,

    /// Preview each highlighted line with this shell command; `{}` is the line,
    /// `{N}` its N-th field, `{N..}` from the N-th field on.
    #[arg(long, value_name = "CMD")]
    preview_cmd: Option<String>,

    /// Field separator for `{N}` in `--preview-cmd` (default: whitespace).
    #[arg(long, value_name = "SEP")]
    delimiter: Option<String>,

    /// Show only the N-th field of each stdin line (split on `--delimiter`, default
    /// whitespace); accepting still prints the whole line.
    #[arg(long, value_name = "N")]
    with_nth: Option<usize>,

    /// No rule between the query line and the results.
    #[arg(long)]
    no_separator: bool,

    /// Treat the first N stdin lines as a fixed header above the list.
    #[arg(long, value_name = "N", default_value_t = 0)]
    header_lines: usize,

    /// Keys that accept and print their name on the first output line (before the
    /// selection), e.g. `--expect ctrl-e,ctrl-x`; an empty first line means Enter.
    #[arg(long, value_name = "KEYS", value_delimiter = ',')]
    expect: Vec<String>,

    /// List files and grep results in one flat list instead of a directory hierarchy
    /// (the default for `--files`, `--paths` and `--grep`).
    #[arg(long)]
    flat: bool,

    /// Stay in this terminal instead of opening a floating pane. Inside zellij,
    /// `pick` opens a popup (a floating pane, sized by the `popup_percent` design
    /// token) by default; `PICK_NO_POPUP=1` also turns it off.
    #[arg(long)]
    no_popup: bool,

    /// Initial query.
    #[arg(long, short, default_value = "")]
    query: String,

    #[arg(long)]
    no_preview: bool,

    /// Disable git status colors and signs.
    #[arg(long)]
    no_git: bool,

    /// Highlight the candidates as code in this language (`bash`, `sql`, ...).
    #[arg(long, value_name = "LANG")]
    syntax: Option<String>,

    /// Number the rows.
    #[arg(long)]
    numbers: bool,

    /// Each stdin line is `EPOCH<TAB>text` (`-` for an unknown time): the text is the candidate and its age is shown beside it.
    #[arg(long)]
    timestamps: bool,

    /// Keep the matches in input order: typing filters but does not rank them (for lists that come newest first).
    #[arg(long)]
    no_sort: bool,
}

/// Parses the command line and runs the picker. Failures exit with code 2.
fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(code) = without_app(&cli) {
        return ExitCode::from(code);
    }
    app::main::<PickApp<Pick>>("pick", cli)
}

/// The cases that need no picker in this process: the usage when nothing is piped in, or the
/// picker inside a zellij popup, whose result is relayed. Returns the exit code when it handled
/// the run.
fn without_app(cli: &Cli) -> Option<u8> {
    if cli.files.is_none() && cli.grep.is_none() && cli.git.is_none() && io::stdin().is_terminal() {
        eprintln!(
            "usage: <command> | pick [--paths DIR]   or   pick --files [DIR]   or   pick --grep [DIR]   or   pick --git refs|commits|stashes"
        );
        return Some(Exit::Failed.into());
    }
    if app::floating::wanted(cli.no_popup) {
        let percent = ui::Theme::load().layout.popup_percent;
        match app::floating::run(std::env::args_os().skip(1).collect(), percent) {
            Ok(code) => return Some(u8::try_from(code).unwrap_or(Exit::Cancelled.into())),
            Err(e) => eprintln!("pick: popup unavailable ({e}); using this terminal"),
        }
    }
    None
}

/// `pick` on the shared picker app. The app draws on `/dev/tty`, so stdin and stdout stay free for
/// the pipe, and prints the selection when it ends.
struct Pick {
    /// Whether `--expect` was given: the first output line then names the key used.
    expecting: bool,
}

impl PickTool for Pick {
    type Args = Cli;

    /// Builds the picker from the options and feeds it candidates.
    fn init(cli: Cli, notify: Arc<dyn Fn() + Send + Sync>) -> io::Result<(Picker, Pick)> {
        let mode = if cli.grep.is_some() { Mode::Grep } else { Mode::Fuzzy };

        let (root, paths) = match (&cli.files, &cli.grep, &cli.paths) {
            (Some(d), _, _) | (None, Some(d), _) | (None, None, Some(d)) => {
                (d.canonicalize()?, true)
            }
            (None, None, None) => (std::env::current_dir()?, false),
        };

        let mut picker = Picker::new(
            PickerOptions {
                mode,
                paths,
                root: root.clone(),
                preview: !cli.no_preview && (paths || cli.git.is_some()),
                git: !cli.no_git,
                query: cli.query,
            },
            notify,
        );

        // Path lists read better as a hierarchy; folder listings and plain text stay flat.
        picker.set_tree(
            !cli.flat
                && ((cli.files.is_some() && !cli.dirs && !cli.only_dirs)
                    || cli.paths.is_some()
                    || cli.grep.is_some()),
        );
        if cli.git.is_some() {
            picker.set_icon(ui::icons::IconProvider::default().git);
        }
        picker.set_separator(!cli.no_separator);
        picker.set_row_style(pick::RowStyle { syntax: cli.syntax.clone(), numbers: cli.numbers });
        picker.set_timestamps(cli.timestamps);
        picker.set_no_sort(cli.no_sort);

        if let Some(title) = &cli.title {
            picker.set_title(title.clone());
        }
        picker.set_expect(&cli.expect).map_err(io::Error::other)?;
        if let Some(cmd) = &cli.preview_cmd {
            picker.set_preview_command(cmd.clone(), cli.delimiter.clone());
        }

        match (&cli.files, cli.git, mode) {
            (Some(_), _, _) if cli.only_dirs => source::spawn_dirs(picker.injector(), root),
            (Some(_), _, _) => {
                source::spawn_files(picker.injector(), root, cli.dirs, cli.max_depth)
            }
            (None, Some(what), _) => source::spawn_git(picker.injector(), root, what.into()),
            (None, None, Mode::Grep) => {} // the picker runs the search itself
            (None, None, Mode::Fuzzy) => {
                let mut reader = io::BufReader::new(io::stdin());
                // The first lines are a fixed header, not candidates.
                let mut header = Vec::new();
                for _ in 0..cli.header_lines {
                    let mut line = String::new();
                    if reader.read_line(&mut line)? == 0 {
                        break;
                    }
                    header.push(line.trim_end_matches(['\n', '\r']).to_string());
                }
                picker.set_header(header);

                let fmt = source::LineFormat {
                    with_nth: cli.with_nth,
                    delimiter: cli.delimiter.clone(),
                    timestamps: cli.timestamps,
                };
                source::spawn_lines_with(picker.injector(), reader, fmt);
            }
        }

        Ok((picker, Pick { expecting: !cli.expect.is_empty() }))
    }

    /// Prints the selection; with `--expect`, the first line names the key used (empty for Enter).
    fn finish(self, result: Action) -> io::Result<u8> {
        let (key, selection) = match result {
            Action::Accept(sel) => (String::new(), sel),
            Action::AcceptWith(k, sel) => (k, sel),
            _ => return Ok(Exit::Cancelled.into()),
        };
        if selection.is_empty() && key.is_empty() {
            return Ok(Exit::NoMatch.into());
        }
        let mut out = io::stdout().lock();
        if self.expecting {
            writeln!(out, "{key}")?;
        }
        for s in selection {
            writeln!(out, "{s}")?;
        }
        Ok(Exit::Done.into())
    }
}

#[derive(Clone, Copy, clap::ValueEnum)]
/// What `--git` lists: refs, commits or stashes.
enum GitWhat {
    Refs,
    Commits,
    Stashes,
}

impl From<GitWhat> for GitSource {
    /// Maps the command-line choice onto the picker's own source type.
    fn from(w: GitWhat) -> Self {
        match w {
            GitWhat::Refs => GitSource::Refs,
            GitWhat::Commits => GitSource::Commits,
            GitWhat::Stashes => GitSource::Stashes,
        }
    }
}
