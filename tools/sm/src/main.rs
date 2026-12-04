//! `sm`: the system monitor: CPU, memory, disks, network and a process list that sorts, filters,
//! shows a tree and sends signals. `sample` reads the machine, `procs` orders the process list,
//! `format` writes sizes and times, and `monitor` is the screen the shared app runner hosts.

/// Sizes, rates and durations as short text.
mod format;

/// The monitor's commands and default keys.
mod keys;

/// The screen: panes of graphs and the process list.
mod monitor;

/// Which panes are shown and where they go.
mod panels;

/// The process list: sorting, filtering and the tree order.
mod procs;

/// Readings of the machine and their history.
mod sample;

use clap::Parser;
use panels::Panel;
use std::process::ExitCode;
use std::time::Duration;

/// System monitor: CPU, memory, disks, network and processes.
#[derive(Parser)]
#[command(version, styles = app::cli::styles())]
struct Cli {
    /// Milliseconds between readings.
    #[arg(short, long, default_value_t = 1000, value_name = "MS", value_parser = parse_interval)]
    interval: u64,

    /// Panels that start hidden: cpu, memory, network, processes, sensors (1 to 5 toggle them while running).
    #[arg(long, value_delimiter = ',', value_parser = parse_panel)]
    hide: Vec<Panel>,
}

/// An interval of at least 250 ms: CPU use needs time between two readings to mean anything.
fn parse_interval(text: &str) -> Result<u64, String> {
    let value: u64 = text.parse().map_err(|_| format!("{text} is not a number of milliseconds"))?;
    if value >= 250 { Ok(value) } else { Err("the interval must be at least 250 ms".into()) }
}

/// A panel by name.
fn parse_panel(text: &str) -> Result<Panel, String> {
    Panel::parse(text)
        .ok_or_else(|| format!("{text} is not a panel (cpu, memory, network, processes, sensors)"))
}

/// Opens the monitor and runs it. Failures exit with code 2.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let args = monitor::Args { interval: Duration::from_millis(cli.interval), hidden: cli.hide };
    app::main::<monitor::Monitor>("sm", args)
}
