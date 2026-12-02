//! Where the lines come from: a file that grows, or a pipe. A file is not loaded: one pass over it
//! notes where each line ends and its level, and a line is read from disk only when it is drawn, so
//! a file of many gigabytes opens as fast as it can be scanned and costs memory per line, not per
//! byte. A pipe cannot be read again, so its lines are kept.
//!
//! The file is checked on the runner's tick instead of through `ui::watch`: that watches whole
//! folders (a log folder is large and busy), while this needs one file's size, and the size also
//! tells when a log was rotated or truncated.

use crate::level::{self, Level};
use std::fs::File;
use std::io::{self, BufRead, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// How many bytes of a line are read for display. A longer line ends there.
const MAX_LINE: u64 = 64 * 1024;

/// How many bytes one read of the file takes while indexing.
const CHUNK: usize = 256 * 1024;

/// How many lines of a pipe one refresh takes, so a flood cannot freeze the screen.
const BATCH: usize = 100_000;

/// What a refresh found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Nothing new.
    None,

    /// Lines were added at the end.
    Grew,

    /// The file got shorter (rotated, truncated): the lines are new, so are all numbers.
    Reset,
}

/// The lines of a log and their levels.
pub struct Source {
    name: String,
    backing: Backing,

    /// The level of each complete line, found while indexing. A line still being written is not here.
    levels: Vec<Level>,
}

/// Where the bytes are.
enum Backing {
    File(FileIndex),
    Lines { lines: Vec<String>, incoming: Option<Receiver<String>> },
}

/// What is known of a file: where each line ends.
struct FileIndex {
    file: File,

    /// The offset just past each line's newline: line `i` ends at `ends[i]` and starts where the one
    /// before ends.
    ends: Vec<u64>,

    /// How many bytes were indexed.
    scanned: u64,

    /// The start of the line being written (no newline yet), kept for its level.
    head: Vec<u8>,
}

impl Source {
    /// Opens `path` and indexes what is in it.
    pub fn file(path: &Path) -> io::Result<Source> {
        let file = File::open(path)?;
        if file.metadata()?.is_dir() {
            return Err(io::Error::other("is a directory"));
        }
        let mut source = Source {
            name: path.file_name().map_or_else(
                || path.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            ),
            backing: Backing::File(FileIndex {
                file,
                ends: Vec::new(),
                scanned: 0,
                head: Vec::new(),
            }),
            levels: Vec::new(),
        };
        source.refresh();
        Ok(source)
    }

    /// The lines of standard input, read on a thread as they come.
    pub fn stdin() -> Source {
        let (sender, incoming) = mpsc::channel();
        std::thread::spawn(move || {
            let mut input = io::stdin().lock();
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match input.read_until(b'\n', &mut buf) {
                    Ok(0) => return,
                    Ok(_) => {}
                    Err(e) => {
                        // A read error is not the end of the input: say so in the stream.
                        log::warn!("reading stdin failed: {e}");
                        let _ = sender.send(format!("lv: reading stdin failed: {e}"));
                        return;
                    }
                }
                let line = String::from_utf8_lossy(trim_newline(&buf)).into_owned();
                if sender.send(line).is_err() {
                    return;
                }
            }
        });
        Source {
            name: "stdin".into(),
            backing: Backing::Lines { lines: Vec::new(), incoming: Some(incoming) },
            levels: Vec::new(),
        }
    }

    /// A source over `lines` already in memory.
    pub fn from_lines(name: &str, lines: Vec<String>) -> Source {
        let mut levels = Vec::with_capacity(lines.len());
        for line in &lines {
            let next = level_of(line.as_bytes(), levels.last().copied());
            levels.push(next);
        }
        Source { name: name.into(), backing: Backing::Lines { lines, incoming: None }, levels }
    }

    /// What the source is called (the file's name, `stdin`).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How many lines there are. A last line without its newline yet counts.
    pub fn len(&self) -> usize {
        match &self.backing {
            Backing::File(index) => {
                let complete = index.ends.last().copied().unwrap_or(0);
                index.ends.len() + usize::from(complete < index.scanned)
            }
            Backing::Lines { lines, .. } => lines.len(),
        }
    }

    /// Whether there are no lines.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The text of line `i` (0 for the first), without its newline; empty when `i` is past the end.
    pub fn line(&self, i: usize) -> String {
        match &self.backing {
            Backing::Lines { lines, .. } => lines.get(i).cloned().unwrap_or_default(),
            Backing::File(index) => index.read(i).unwrap_or_default(),
        }
    }

    /// The level of line `i`. A line that does not say, and starts with a blank (a stack trace, a
    /// wrapped message), has the level of the line before it, so filtering by level keeps the trace
    /// with its error.
    pub fn level(&self, i: usize) -> Level {
        if let Some(&known) = self.levels.get(i) {
            return known;
        }
        let before = i.checked_sub(1).map(|j| self.level(j));
        level_of(self.line(i).as_bytes(), before)
    }

    /// Reads what was added since the last call.
    pub fn refresh(&mut self) -> Change {
        match &mut self.backing {
            Backing::File(index) => index.refresh(&mut self.levels).unwrap_or(Change::None),
            Backing::Lines { lines, incoming } => {
                let Some(incoming) = incoming else { return Change::None };
                let before = lines.len();
                for _ in 0..BATCH {
                    match incoming.try_recv() {
                        Ok(line) => {
                            self.levels
                                .push(level_of(line.as_bytes(), self.levels.last().copied()));
                            lines.push(line);
                        }
                        // Nothing yet, or the pipe closed and nothing more will come.
                        Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
                    }
                }
                if lines.len() > before { Change::Grew } else { Change::None }
            }
        }
    }
}

impl FileIndex {
    /// Indexes the bytes added since the last call. A file shorter than what was indexed was
    /// replaced: it is indexed again from the start.
    fn refresh(&mut self, levels: &mut Vec<Level>) -> io::Result<Change> {
        let size = self.file.metadata()?.len();
        let mut change = Change::None;

        if size < self.scanned {
            self.ends.clear();
            self.head.clear();
            levels.clear();
            self.scanned = 0;
            change = Change::Reset;
        }
        if size == self.scanned {
            return Ok(change);
        }

        let before = self.scanned;
        let mut file = &self.file;
        file.seek(SeekFrom::Start(self.scanned))?;
        let mut buf = vec![0; CHUNK];

        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];
            let mut start = 0;
            while let Some(found) = chunk[start..].iter().position(|&b| b == b'\n') {
                let end = start + found;
                extend_head(&mut self.head, &chunk[start..end]);
                self.ends.push(self.scanned + end as u64 + 1);
                levels.push(level_of(&self.head, levels.last().copied()));
                self.head.clear();
                start = end + 1;
            }
            extend_head(&mut self.head, &chunk[start..]);
            self.scanned += n as u64;
        }

        if change == Change::None && self.scanned > before {
            change = Change::Grew;
        }

        Ok(change)
    }

    /// Reads line `i` from the file.
    fn read(&self, i: usize) -> io::Result<String> {
        let start = match i.checked_sub(1) {
            Some(before) => *self.ends.get(before).ok_or_else(past_the_end)?,
            None => 0,
        };
        let end = self.ends.get(i).copied().unwrap_or(self.scanned);
        if start >= end && i >= self.ends.len() {
            return Err(past_the_end());
        }
        let mut file = &self.file;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = Vec::new();
        file.take((end - start).min(MAX_LINE)).read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(trim_newline(&bytes)).into_owned())
    }
}

/// The error for a line number past the last line.
fn past_the_end() -> io::Error {
    io::Error::other("no such line")
}

/// Adds `bytes` to `head` up to the few hundred bytes a level is looked for in.
fn extend_head(head: &mut Vec<u8>, bytes: &[u8]) {
    let room = level::HEAD.saturating_sub(head.len());
    head.extend_from_slice(&bytes[..bytes.len().min(room)]);
}

/// The level of a line given its first bytes and the level of the line before it.
fn level_of(head: &[u8], before: Option<Level>) -> Level {
    let text = String::from_utf8_lossy(head);
    match level::detect(&text) {
        Level::Unknown if text.starts_with([' ', '\t']) => before.unwrap_or_default(),
        level => level,
    }
}

/// `bytes` without the newline (and carriage return) that ends it.
fn trim_newline(bytes: &[u8]) -> &[u8] {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    bytes.strip_suffix(b"\r").unwrap_or(bytes)
}

/// Tests for the source.
#[cfg(test)]
mod tests;
