//! Facts about a file read from its bytes.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Guesses whether a file is text by looking for a zero byte in its first 8 KiB.
/// A file that cannot be read is not text.
pub fn is_text(path: &Path) -> bool {
    let mut buf = [0u8; 8192];
    File::open(path)
        .and_then(|mut f| f.read(&mut buf))
        .map(|n| !buf[..n].contains(&0))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests;
