//! Recently used commands, for the command palette: the last ones run come first, like in
//! VS Code and Zed. Each tool has a small file of its own (`$XDG_STATE_HOME/ui/recent/<tool>`,
//! default `~/.local/state/ui/recent/<tool>`), one command id per line, the newest last, kept
//! short. Failing to read or write it never stops a tool: the palette just has no history, and the
//! failure is logged. A history that exists but cannot be read is never written over.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// How many commands are remembered per tool.
const KEPT: usize = 20;

/// Where the history of `tool` lives (`UI_RECENT_DIR` moves the folder of the histories, for
/// tests). `None` when the machine has no state folder, or `tool` is not a plain file name.
fn path(tool: &str) -> Option<PathBuf> {
    if tool.is_empty() || tool.starts_with('.') || tool.contains(['/', '\\']) {
        return None;
    }

    let dir = std::env::var_os("UI_RECENT_DIR").map(PathBuf::from).or_else(|| {
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
        Some(state.join("ui/recent"))
    })?;
    Some(dir.join(tool))
}

/// Read every id from the history file, oldest first; a missing file is an empty history, a file
/// that cannot be read is an error.
fn read(path: &Path) -> io::Result<Vec<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text.lines().filter(|l| !l.is_empty()).map(str::to_string).collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// The ids last run in `tool`, newest first.
pub(super) fn load(tool: &str) -> Vec<String> {
    path(tool).map(|p| load_from(&p)).unwrap_or_default()
}

/// Remember that `id` was just run in `tool`.
pub(super) fn record(tool: &str, id: &str) {
    if let Some(p) = path(tool) {
        record_to(&p, id);
    }
}

/// `load` against a given file, so tests do not touch the real history.
fn load_from(path: &Path) -> Vec<String> {
    match read(path) {
        Ok(ids) => ids.into_iter().rev().collect(),
        Err(e) => {
            log::warn!("recent history not read from {}: {e}", path.display());
            Vec::new()
        }
    }
}

/// `record` against a given file, so tests do not touch the real history.
fn record_to(path: &Path, id: &str) {
    // An unreadable history is left as it is: writing a new one from nothing would erase it.
    let mut ids = match read(path) {
        Ok(ids) => ids,
        Err(e) => {
            log::warn!("recent history not saved, it cannot be read from {}: {e}", path.display());
            return;
        }
    };
    ids.retain(|i| i != id);
    ids.push(id.to_string());

    // Keep the newest few.
    let surplus = ids.len().saturating_sub(KEPT);
    ids.drain(..surplus);

    if let Some(dir) = path.parent()
        && let Err(e) = fs::create_dir_all(dir)
    {
        log::warn!("recent history not saved, {} cannot be created: {e}", dir.display());
        return;
    }

    let text: String = ids.iter().map(|i| format!("{i}\n")).collect();
    if let Err(e) = fs::write(path, text) {
        log::warn!("recent history not saved to {}: {e}", path.display());
    }
}

/// `items` with the recently used ones first (newest first), the rest in their order.
pub(super) fn order<T>(items: Vec<T>, recent: &[String], id_of: impl Fn(&T) -> &str) -> Vec<T> {
    let mut first: Vec<Option<T>> = (0..recent.len()).map(|_| None).collect();
    let mut rest = Vec::new();
    for item in items {
        match recent.iter().position(|r| r == id_of(&item)) {
            Some(i) => first[i] = Some(item),
            None => rest.push(item),
        }
    }
    first.into_iter().flatten().chain(rest).collect()
}

#[cfg(test)]
mod tests;
