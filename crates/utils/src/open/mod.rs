//! Opening a file with another program.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::file::is_text;
use crate::shell::quote;

/// The editor named by `$EDITOR`. It is an error when it is unset or empty: no editor is
/// guessed.
pub fn editor() -> Result<String, String> {
    match std::env::var("EDITOR") {
        Ok(editor) if !editor.trim().is_empty() => Ok(editor),
        _ => Err("EDITOR is not set".into()),
    }
}

/// Runs `command path` through `sh` and waits for it, so a command with its own arguments
/// (`code -w`) works. An empty command is an error, not a silent success.
pub fn with_command(command: &str, path: &Path) -> Result<(), String> {
    if command.trim().is_empty() {
        log::warn!("no command to open {} with", path.display());
        return Err("no command to open the file with".into());
    }

    let script = format!("{command} {}", quote(&path.to_string_lossy()));
    log::info!("opening {} with {command}", path.display());
    match Command::new("sh").arg("-c").arg(script).status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => {
            log::warn!("{command} exited with {s}");
            Err(format!("{command} exited with {s}"))
        }
        Err(e) => {
            log::warn!("{command} did not start: {e}");
            Err(format!("{command}: {e}"))
        }
    }
}

/// A way to open a path: a name to show and the command that does it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opener {
    pub name: String,
    pub command: String,
}

/// The ways to open a path that need no typing: the editor, when `$EDITOR` is set, and the system
/// opener.
pub fn openers() -> Vec<Opener> {
    let mut openers = Vec::new();

    if let Ok(editor) = editor() {
        openers.push(Opener { name: format!("editor ({editor})"), command: editor });
    }

    let opener = system_opener();
    openers.push(Opener { name: format!("system opener ({opener})"), command: opener.to_string() });
    openers
}

/// The program that opens a path the way the desktop does: `open` on macOS, `xdg-open` elsewhere.
pub fn system_opener() -> &'static str {
    if cfg!(target_os = "macos") { "open" } else { "xdg-open" }
}

/// Opens `path` the way a person expects: a text file in `$EDITOR` (waits for it to close),
/// anything else in the system opener (does not wait).
pub fn auto(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("{} does not exist", path.display()));
    }

    if is_text(path) {
        return with_command(&editor()?, path);
    }

    let opener = system_opener();
    log::info!("opening {} with {opener}", path.display());
    Command::new(opener)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{opener}: {e}"))
}

#[cfg(test)]
mod tests;
