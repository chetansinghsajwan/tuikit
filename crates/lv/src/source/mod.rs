//! Where the records come from: a file that grows, or a pipe. A record is a line that starts one
//! and the lines that continue it (see `record`). A file is not loaded: one pass over it notes where
//! each record starts and its level, and a record is read from disk only when it is drawn, so a
//! file of many gigabytes opens as fast as it can be scanned and costs memory per record, not per
//! byte. A pipe cannot be read again, so its records are kept.
//!
//! The file is checked on the runner's tick instead of through `watch`: that watches whole
//! folders (a log folder is large and busy), while this needs one file's size, and the size also
//! tells when a log was rotated or truncated.

use crate::level::{self, Level};
use crate::record;
use std::fs::File;
use std::io::{self, BufRead, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// How many bytes of a record are read for display. A longer record ends there.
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

    /// Records were added at the end, or the last one got longer.
    Grew,

    /// The file got shorter (rotated, truncated): the records are new, so are all numbers.
    Reset,
}

/// The records of a log and their levels.
pub struct Source {
    name: String,
    backing: Backing,

    /// The level of each record, from the line that starts it.
    levels: Vec<Level>,

    /// What decides whether the next line starts a record.
    tail: Tail,
}

/// What the last record was, which decides how the next line is grouped.
#[derive(Default)]
struct Tail {
    /// Whether the last record started with a time stamp; `None` before the first line.
    is_stamped: Option<bool>,
}

impl Tail {
    /// Takes in a line (the start of it is enough). Gives its level when it starts a record, and
    /// `None` when it continues the last one.
    fn take(&mut self, head: &str) -> Option<Level> {
        if !record::starts_record(head, self.is_stamped) {
            return None;
        }
        self.is_stamped = Some(record::is_stamped(head));
        Some(record::level_of(head))
    }
}

/// Where the bytes are.
enum Backing {
    File(FileIndex),
    Records { records: Vec<String>, incoming: Option<Receiver<String>> },
}

/// What is known of a file: where each record starts.
struct FileIndex {
    file: File,

    /// The offset of the first byte of each record: record `i` ends where record `i + 1` starts,
    /// and the last one at `complete`.
    starts: Vec<u64>,

    /// The offset just past the last line that has its newline. A line still being written is not
    /// in any record until it ends.
    complete: u64,

    /// How many bytes were read.
    scanned: u64,

    /// The start of the line being written (no newline yet), kept to tell what it starts.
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
                starts: Vec::new(),
                complete: 0,
                scanned: 0,
                head: Vec::new(),
            }),
            levels: Vec::new(),
            tail: Tail::default(),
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
            backing: Backing::Records { records: Vec::new(), incoming: Some(incoming) },
            levels: Vec::new(),
            tail: Tail::default(),
        }
    }

    /// A source over `lines` already in memory.
    pub fn from_lines(name: &str, lines: Vec<String>) -> Source {
        let mut source = Source {
            name: name.into(),
            backing: Backing::Records { records: Vec::new(), incoming: None },
            levels: Vec::new(),
            tail: Tail::default(),
        };
        for line in lines {
            source.push_line(line);
        }
        source
    }

    /// What the source is called (the file's name, `stdin`).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How many records there are.
    pub fn len(&self) -> usize {
        match &self.backing {
            Backing::File(index) => index.starts.len(),
            Backing::Records { records, .. } => records.len(),
        }
    }

    /// Whether there are no records.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The text of record `i` (0 for the first): its lines, without the newline that ends it;
    /// empty when `i` is past the end.
    pub fn text(&self, i: usize) -> String {
        match &self.backing {
            Backing::Records { records, .. } => records.get(i).cloned().unwrap_or_default(),
            Backing::File(index) => index.read(i).unwrap_or_default(),
        }
    }

    /// The level of record `i`, from the line that starts it.
    pub fn level(&self, i: usize) -> Level {
        self.levels.get(i).copied().unwrap_or_default()
    }

    /// Reads what was added since the last call.
    pub fn refresh(&mut self) -> Change {
        match &mut self.backing {
            Backing::File(index) => {
                index.refresh(&mut self.levels, &mut self.tail).unwrap_or(Change::None)
            }
            Backing::Records { incoming, .. } => {
                let Some(incoming) = incoming else { return Change::None };
                let mut lines = Vec::new();
                for _ in 0..BATCH {
                    match incoming.try_recv() {
                        Ok(line) => lines.push(line),
                        // Nothing yet, or the pipe closed and nothing more will come.
                        Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
                    }
                }
                let is_new = !lines.is_empty();
                for line in lines {
                    self.push_line(line);
                }
                if is_new { Change::Grew } else { Change::None }
            }
        }
    }

    /// Adds a line of a pipe or of memory: a new record, or the end of the last one.
    fn push_line(&mut self, line: String) {
        let Backing::Records { records, .. } = &mut self.backing else { return };
        match self.tail.take(&line) {
            Some(level) => {
                self.levels.push(level);
                records.push(line);
            }
            None => {
                if let Some(last) = records.last_mut() {
                    last.push('\n');
                    last.push_str(&line);
                }
            }
        }
    }
}

impl FileIndex {
    /// Indexes the bytes added since the last call. A file shorter than what was read was
    /// replaced: it is indexed again from the start.
    fn refresh(&mut self, levels: &mut Vec<Level>, tail: &mut Tail) -> io::Result<Change> {
        let size = self.file.metadata()?.len();
        let mut change = Change::None;

        if size < self.scanned {
            self.starts.clear();
            self.head.clear();
            levels.clear();
            *tail = Tail::default();
            self.complete = 0;
            self.scanned = 0;
            change = Change::Reset;
        }
        if size == self.scanned {
            return Ok(change);
        }

        let before = self.scanned;
        let records_before = self.starts.len();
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
                if let Some(level) = tail.take(&String::from_utf8_lossy(&self.head)) {
                    self.starts.push(self.complete);
                    levels.push(level);
                }
                self.head.clear();
                self.complete = self.scanned + end as u64 + 1;
                start = end + 1;
            }
            extend_head(&mut self.head, &chunk[start..]);
            self.scanned += n as u64;
        }

        // A continuation line makes the last record longer, so that is a change too.
        if change == Change::None && (self.starts.len() > records_before || self.complete > before)
        {
            change = Change::Grew;
        }

        Ok(change)
    }

    /// Reads record `i` from the file.
    fn read(&self, i: usize) -> io::Result<String> {
        let start = *self.starts.get(i).ok_or_else(past_the_end)?;
        let end = self.starts.get(i + 1).copied().unwrap_or(self.complete);
        let mut file = &self.file;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = Vec::new();
        file.take((end - start).min(MAX_LINE)).read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(trim_newline(&bytes)).replace("\r\n", "\n"))
    }
}

/// The error for a record number past the last record.
fn past_the_end() -> io::Error {
    io::Error::other("no such record")
}

/// Adds `bytes` to `head` up to the few hundred bytes the start of a line is looked at in.
fn extend_head(head: &mut Vec<u8>, bytes: &[u8]) {
    let room = level::HEAD.saturating_sub(head.len());
    head.extend_from_slice(&bytes[..bytes.len().min(room)]);
}

/// `bytes` without the newline (and carriage return) that ends it.
fn trim_newline(bytes: &[u8]) -> &[u8] {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    bytes.strip_suffix(b"\r").unwrap_or(bytes)
}

/// Tests for the source.
#[cfg(test)]
mod tests;
