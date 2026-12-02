//! `$XDG_CONFIG_HOME/pv/config.toml` (else `~/.config/pv/config.toml`).

use serde::Deserialize;
use std::path::PathBuf;

/// The settings of `pv`, read from its config file.
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Git status colors and signs. On by default; `--no-git` also disables it.
    pub git: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { git: true }
    }
}

impl Config {
    /// Where the config file lives, if the config or home folder is known.
    pub fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("pv/config.toml"))
    }

    /// The defaults when there is no config file; an unreadable or invalid file is an error that
    /// names the file.
    pub fn load() -> Result<Self, String> {
        match Self::path() {
            Some(path) => Self::load_from(&path),
            None => Ok(Self::default()),
        }
    }

    /// The config at `path`: the defaults when the file does not exist, an error when it cannot be
    /// read or is not valid.
    fn load_from(path: &std::path::Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };

        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Tests for reading the config file.
#[cfg(test)]
mod tests;
