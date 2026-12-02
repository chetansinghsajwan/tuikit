//! Bookmarks: one key to a folder, kept in `$XDG_STATE_HOME/files/bookmarks`
//! (default `~/.local/state/files/bookmarks`), one `key<TAB>path` per line.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The saved key-to-folder bookmarks, optionally backed by a file so they outlive the session.
#[derive(Debug, Default, Clone)]
pub struct Bookmarks {
    file: Option<PathBuf>,
    map: BTreeMap<char, PathBuf>,

    /// Why the file could not be read. While set, nothing is saved, so a file that exists but
    /// cannot be read is never overwritten with an empty list.
    unreadable: Option<String>,

    /// How many lines of the file were not bookmarks and were left out.
    skipped: usize,
}

/// Where bookmarks live unless told otherwise.
pub fn default_path() -> Option<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(state.join("files/bookmarks"))
}

impl Bookmarks {
    /// Load from `file`; `None` keeps them in memory only. Only a missing file is an empty list:
    /// a file that cannot be read keeps the list empty and refuses to save (see `problem`), and
    /// lines that are not a `key<TAB>path` pair are logged and counted in `problem`.
    pub fn load(file: Option<PathBuf>) -> Bookmarks {
        let mut map = BTreeMap::new();
        let mut unreadable = None;
        let mut skipped = 0;
        if let Some(path) = &file {
            match fs::read_to_string(path) {
                Ok(text) => skipped = parse(&text, &mut map),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => {
                    log::warn!("cannot read the bookmarks file {}: {e}", path.display());
                    unreadable = Some(format!("cannot read {}: {e}", path.display()));
                }
            }
        }
        Bookmarks { file, map, unreadable, skipped }
    }

    /// What went wrong while loading, to show the user: the read error, or the number of lines
    /// that were left out. `None` when everything loaded.
    pub fn problem(&self) -> Option<String> {
        if let Some(e) = &self.unreadable {
            return Some(format!("{e}; bookmarks will not be saved"));
        }
        (self.skipped > 0).then(|| {
            let file = self.file.as_deref().map(|f| f.display().to_string()).unwrap_or_default();
            format!("skipped {} invalid bookmark line(s) in {file}", self.skipped)
        })
    }

    /// The folder saved under `key`, if any.
    pub fn get(&self, key: char) -> Option<&Path> {
        self.map.get(&key).map(PathBuf::as_path)
    }

    /// Every bookmark in key order, for listing them in a menu.
    pub fn iter(&self) -> impl Iterator<Item = (char, &Path)> {
        self.map.iter().map(|(k, p)| (*k, p.as_path()))
    }

    /// Save `path` under `key` (replacing any old one) and write the file.
    pub fn set(&mut self, key: char, path: PathBuf) -> io::Result<()> {
        self.check_writable()?;
        self.map.insert(key, path);
        self.save()
    }

    /// Delete the bookmark under `key`; says whether there was one.
    pub fn remove(&mut self, key: char) -> io::Result<bool> {
        self.check_writable()?;
        let had = self.map.remove(&key).is_some();
        self.save()?;
        Ok(had)
    }

    /// Fails when the file could not be read at load, so a save cannot wipe the bookmarks in it.
    fn check_writable(&self) -> io::Result<()> {
        match &self.unreadable {
            Some(e) => Err(io::Error::other(e.clone())),
            None => Ok(()),
        }
    }

    /// Write all bookmarks to the file, creating its folder; a no-op when memory-only.
    fn save(&self) -> io::Result<()> {
        let Some(file) = &self.file else { return Ok(()) };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let text: String =
            self.map.iter().map(|(k, p)| format!("{k}\t{}\n", p.display())).collect();
        fs::write(file, text)
    }
}

/// Reads the `key<TAB>path` lines of the file into `map` and returns how many lines were not
/// one (no tab, or a key that is not exactly one character); each is logged.
fn parse(text: &str, map: &mut BTreeMap<char, PathBuf>) -> usize {
    let mut skipped = 0;
    for line in text.lines().filter(|l| !l.is_empty()) {
        let key = line.split_once('\t').and_then(|(k, p)| {
            let mut chars = k.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Some((c, p)),
                _ => None,
            }
        });

        match key {
            Some((c, p)) => {
                map.insert(c, PathBuf::from(p));
            }
            None => {
                log::warn!("skipped an invalid bookmark line: {line:?}");
                skipped += 1;
            }
        }
    }
    skipped
}

#[cfg(test)]
mod tests;
