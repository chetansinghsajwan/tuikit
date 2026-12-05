//! Opening a file with another program.

use std::path::Path;
use std::process::Command;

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

#[cfg(test)]
mod tests;
