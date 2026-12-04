//! The `kanata-status` binary: wires the config and the daemon link into the app runner.

use clap::Parser;
use kanata_status::{App, Options};
use std::path::PathBuf;
use std::process::ExitCode;

/// The keyboard, the active kanata layer, the keys held and the keys pressed.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    /// The kanata config to draw (default: $KANATA_CFG, else ~/.config/kanata/kanata.kbd).
    #[arg(long)]
    cfg: Option<PathBuf>,

    /// Where `kb daemon` serves its state.
    #[arg(long, default_value = "127.0.0.1:6667")]
    addr: String,
}

/// Finds the kanata config when `--cfg` is not given, honouring `$KANATA_CFG` and XDG.
fn default_cfg() -> PathBuf {
    if let Some(p) = std::env::var_os("KANATA_CFG") {
        return p.into();
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_default();
    config.join("kanata/kanata.kbd")
}

/// Entry point: loads the theme config, runs the app and maps a failure to exit code 2.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let options = Options { cfg: cli.cfg.unwrap_or_else(default_cfg), addr: cli.addr };
    app::main::<App>("kanata-status", options)
}
