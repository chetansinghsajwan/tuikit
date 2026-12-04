//! The user's configuration of a tool: one TOML file shared by every tool and one of its own.
//!
//! ```toml
//! leader = "space"            # the key `leader` stands for in bindings
//! animations = "on"           # "on", "reduced" (spinner only) or "off"
//! animation_speed = 1.0       # 2.0 moves twice as fast, 0.5 half as fast
//! log_level = "info"          # what the tool writes to its log: error, warn, info, debug or trace
//!
//! [keys]                      # command id -> key(s); an empty list unbinds the command
//! "nav.down" = ["j", "down"]
//! "change.stage" = "s"
//! "remote.push" = "leader r p"
//! ```
//!
//! `$XDG_CONFIG_HOME/ui/config.toml` (`$UI_CONFIG`) holds what all tools share; the tool's own
//! `$XDG_CONFIG_HOME/<tool>/config.toml` (`$UI_TOOL_CONFIG`) overrides it. A tool calls `init`
//! once at startup, before it builds its keymaps; `Keymap::new` then applies the result.
//! A file that is missing is fine; one that cannot be read or parsed is reported by `init` and
//! skipped, so a typo never leaves a tool without keys.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The merged configuration of a tool: the shared file overlaid by the tool's own.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Config {
    pub leader: Option<String>,

    /// `on`, `reduced` or `off` (see `anim`).
    pub animations: Option<String>,

    /// How fast motion plays: 1.0 as designed, 2.0 twice as fast (see `anim::speed`).
    pub animation_speed: Option<f32>,

    /// How much the tool writes to its log: `error`, `warn`, `info`, `debug` or `trace` (the runner reads it).
    pub log_level: Option<String>,

    /// Command id -> its keys.
    pub keys: BTreeMap<String, Vec<String>>,
}

/// How a binding may be written in the file: one key or a list of keys.
#[derive(Deserialize)]
#[serde(untagged)]
enum Keys {
    One(String),
    Many(Vec<String>),
}

/// The shape of one config file as parsed from TOML, before files are merged.
#[derive(Deserialize, Default)]
struct File {
    leader: Option<String>,
    animations: Option<String>,
    animation_speed: Option<f32>,
    log_level: Option<String>,

    #[serde(default)]
    keys: BTreeMap<String, Keys>,
}

/// The configuration loaded by `init`, kept for the whole process so `get` is cheap.
static CONFIG: OnceLock<Config> = OnceLock::new();

/// The config directory: `$XDG_CONFIG_HOME`, else `~/.config`.
fn base() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
}

/// The two files read for `tool`, the shared one first.
pub fn paths(tool: &str) -> Vec<PathBuf> {
    let shared = std::env::var_os("UI_CONFIG")
        .map(PathBuf::from)
        .or_else(|| base().map(|b| b.join("ui/config.toml")));
    let own = std::env::var_os("UI_TOOL_CONFIG")
        .map(PathBuf::from)
        .or_else(|| base().map(|b| b.join(tool).join("config.toml")));
    shared.into_iter().chain(own).collect()
}

impl Config {
    /// Read `files` in order, later ones winning; the second value lists what was wrong.
    pub fn read(files: &[PathBuf]) -> (Config, Vec<String>) {
        let mut cfg = Config::default();
        let mut problems = Vec::new();
        for path in files {
            match Self::read_file(path) {
                Ok(Some(f)) => cfg.merge(f),
                Ok(None) => {}
                Err(e) => problems.push(e),
            }
        }
        (cfg, problems)
    }

    /// Read and parse one file. A missing file is fine (`None`); an unreadable or invalid one
    /// is an error.
    fn read_file(path: &Path) -> Result<Option<File>, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        log::debug!("config read from {}", path.display());
        toml::from_str::<File>(&text)
            .map(Some)
            .map_err(|e| format!("{}: {}", path.display(), e.message()))
    }

    /// Fold one file into the configuration; what the file sets replaces what was there.
    fn merge(&mut self, f: File) {
        if f.leader.is_some() {
            self.leader = f.leader;
        }
        if f.animations.is_some() {
            self.animations = f.animations;
        }
        if f.animation_speed.is_some() {
            self.animation_speed = f.animation_speed;
        }
        if f.log_level.is_some() {
            self.log_level = f.log_level;
        }
        for (id, keys) in f.keys {
            self.keys.insert(
                id,
                match keys {
                    Keys::One(k) => vec![k],
                    Keys::Many(ks) => ks,
                },
            );
        }
    }
}

/// Load the configuration of `tool` for the rest of the process; what was wrong with the files
/// is returned for the tool to print before it takes over the screen.
///
/// # Panics
///
/// When the configuration is already set (see [`set`]).
pub fn init(tool: &str) -> Vec<String> {
    let (cfg, problems) = Config::read(&paths(tool));
    set(cfg).expect("a tool loads its config once, at startup");
    problems
}

/// Sets the configuration for the rest of the process. A tool does it once, at startup, through
/// `init`; a test that needs a config sets its own (`Config::default()` is every setting unset).
/// Fails when the configuration is already set, so a second set is never dropped without a word.
pub fn set(config: Config) -> Result<(), AlreadySet> {
    CONFIG.set(config).map_err(|_| AlreadySet)
}

/// Sets the default configuration (every setting unset) without reading any file: for a test, which
/// must not depend on the config of whoever runs it. Fails like `set` when it is already set.
pub fn init_default() -> Result<(), AlreadySet> {
    set(Config::default())
}

/// The configuration was already set; it is set once per process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlreadySet;

impl std::fmt::Display for AlreadySet {
    /// Says what went wrong, for the message of the panic in `init`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the config is already set")
    }
}

impl std::error::Error for AlreadySet {}

/// `init`, printing what was wrong as `tool: problem` on stderr. For a tool that starts without
/// `app::main` because it runs a command that draws no app.
pub fn init_and_report(tool: &str) {
    for problem in init(tool) {
        eprintln!("{tool}: {problem}");
    }
}

/// The loaded configuration.
///
/// # Panics
///
/// Before `init`: reading a setting early would silently use the defaults and hide a tool that
/// forgot to load its config.
pub fn get() -> &'static Config {
    CONFIG.get().expect("config::get was called before config::init: load the config at startup")
}

#[cfg(test)]
mod tests;
