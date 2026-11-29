//! The `kanata-status` binary: wires the config and the daemon link into the app runner.

use clap::Parser;
use kanata_status::kbd::Config;
use kanata_status::{App, link};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc;

/// The keyboard, the active kanata layer, the keys held and the keys pressed.
#[derive(Parser)]
#[command(version)]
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
    app::main("kanata-status", || build(Cli::parse()))
}

/// Parses the config and follows the daemon, and builds the app over them.
fn build(cli: Cli) -> Result<App, String> {
    let path = cli.cfg.unwrap_or_else(default_cfg);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let cfg = Config::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let (tx, rx) = mpsc::channel();
    link::follow(cli.addr.clone(), move |e| tx.send(e).is_ok());
    Ok(App::new(cfg, cli.addr).with_events(rx))
}
