//! The clipboard history on disk: its file format, location and the rules for adding to it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Entries kept; the oldest go first.
pub const MAX_ENTRIES: usize = 1000;

/// Separates entries in the history file. Text cannot hold a NUL, so it never clashes.
const SEP: char = '\0';

/// One remembered copy.
pub struct Entry {
    /// Seconds since the epoch when it was copied.
    pub time: u64,

    /// The copied text.
    pub text: String,
}

/// The history file, under the user's state directory.
fn history_path() -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("cb").join("history")
}

/// Parses the history file contents (`time\ntext` entries separated by NUL), oldest first. A
/// record that is not `time\ntext` is left out and logged, and the count of those is returned
/// beside the entries so the caller can tell the user.
pub fn parse(data: &str) -> (Vec<Entry>, usize) {
    let mut entries = Vec::new();
    let mut dropped = 0;

    // The file ends with a separator, so the last piece is empty and is not a record.
    for rec in data.split(SEP).filter(|r| !r.is_empty()) {
        match rec.split_once('\n').and_then(|(time, text)| Some((time.parse().ok()?, text))) {
            Some((time, text)) => entries.push(Entry { time, text: text.to_string() }),
            None => {
                log::warn!("dropped a malformed history record: {rec:?}");
                dropped += 1;
            }
        }
    }
    (entries, dropped)
}

/// Writes the entries in the file format.
pub fn serialize(entries: &[Entry]) -> String {
    entries.iter().map(|e| format!("{}\n{}{SEP}", e.time, e.text)).collect()
}

/// Reads the history. Only a missing file is an empty history; a file that cannot be read is an
/// error, so `record` and `remove` never save over it. Malformed records are dropped (logged).
pub fn load() -> io::Result<Vec<Entry>> {
    load_from(&history_path())
}

/// `load` for the history file at `path`.
fn load_from(path: &Path) -> io::Result<Vec<Entry>> {
    match fs::read_to_string(path) {
        Ok(data) => {
            let (entries, dropped) = parse(&data);
            if dropped > 0 {
                log::warn!("dropped {dropped} malformed record(s) from {}", path.display());
            }
            Ok(entries)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(io::Error::new(e.kind(), format!("cannot read {}: {e}", path.display()))),
    }
}

/// Replaces the history file, creating its directory.
pub fn save(entries: &[Entry]) -> io::Result<()> {
    let path = history_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, serialize(entries))
}

/// Adds `text` as the newest entry: an older copy of the same text is dropped, so each text
/// appears once, and the oldest entries beyond the cap go. Blank text is not recorded.
pub fn push(entries: &mut Vec<Entry>, text: &str, time: u64) {
    if text.trim().is_empty() {
        return;
    }
    entries.retain(|e| e.text != text);
    entries.push(Entry { time, text: text.to_string() });
    let extra = entries.len().saturating_sub(MAX_ENTRIES);
    entries.drain(..extra);
}

/// The current time in seconds since the epoch.
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Records `text` as the newest entry of the history file.
pub fn record(text: &str) -> io::Result<()> {
    let mut entries = load()?;
    push(&mut entries, text, now());
    save(&entries)
}

/// Removes every entry with this text from the history file.
pub fn remove(text: &str) -> io::Result<()> {
    let mut entries = load()?;
    entries.retain(|e| e.text != text);
    save(&entries)
}

#[cfg(test)]
mod tests;
