//! Recently used commands, for the command palettes: the last ones run come first, like in
//! VS Code and Zed. One small file (`$XDG_STATE_HOME/ui/recent`, default
//! `~/.local/state/ui/recent`), one `tool<TAB>id` line per entry, the newest last, kept short per
//! tool. Failing to read or write it never stops a tool: the palette just has no history, and the
//! failure is logged. A history that exists but cannot be read is never written over.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// How many commands are remembered per tool.
const KEPT: usize = 20;

/// Where the history lives (`UI_RECENT_FILE` overrides it, for tests).
pub fn path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("UI_RECENT_FILE") {
        return Some(PathBuf::from(p));
    }
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(state.join("ui/recent"))
}

/// Read every `(tool, id)` pair from the history file; a missing file is an empty history, a file
/// that cannot be read is an error.
fn read(path: &Path) -> io::Result<Vec<(String, String)>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };

    Ok(text
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(t, i)| (t.to_string(), i.to_string()))
        .collect())
}

/// The ids last run in `tool`, newest first.
pub fn load(tool: &str) -> Vec<String> {
    path().map(|p| load_from(&p, tool)).unwrap_or_default()
}

/// Remember that `id` was just run in `tool`.
pub fn record(tool: &str, id: &str) {
    if let Some(p) = path() {
        record_to(&p, tool, id);
    }
}

/// `load` against a given file, so tests do not touch the real history.
pub fn load_from(path: &Path, tool: &str) -> Vec<String> {
    match read(path) {
        Ok(entries) => {
            entries.into_iter().rev().filter(|(t, _)| t == tool).map(|(_, i)| i).collect()
        }
        Err(e) => {
            log::warn!("recent history not read from {}: {e}", path.display());
            Vec::new()
        }
    }
}

/// `record` against a given file, so tests do not touch the real history.
pub fn record_to(path: &Path, tool: &str, id: &str) {
    // An unreadable history is left as it is: writing a new one from nothing would erase it.
    let mut entries = match read(path) {
        Ok(entries) => entries,
        Err(e) => {
            log::warn!("recent history not saved, it cannot be read from {}: {e}", path.display());
            return;
        }
    };
    entries.retain(|(t, i)| !(t == tool && i == id));
    entries.push((tool.to_string(), id.to_string()));

    // Keep the newest few of this tool; other tools' lines stay as they are.
    let mut seen = 0;
    let mut keep: Vec<(String, String)> = Vec::new();
    for e in entries.into_iter().rev() {
        if e.0 == tool {
            seen += 1;
            if seen > KEPT {
                continue;
            }
        }
        keep.push(e);
    }
    keep.reverse();

    if let Some(dir) = path.parent()
        && let Err(e) = fs::create_dir_all(dir)
    {
        log::warn!("recent history not saved, {} cannot be created: {e}", dir.display());
        return;
    }

    let text: String = keep.iter().map(|(t, i)| format!("{t}\t{i}\n")).collect();
    if let Err(e) = fs::write(path, text) {
        log::warn!("recent history not saved to {}: {e}", path.display());
    }
}

/// `items` with the recently used ones first (newest first), the rest in their order.
pub fn order<T>(items: Vec<T>, recent: &[String], id_of: impl Fn(&T) -> &str) -> Vec<T> {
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
