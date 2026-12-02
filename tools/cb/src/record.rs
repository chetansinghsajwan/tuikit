//! Recording: `cb store` records one text, `cb copy` copies one and records it, `cb watch` records
//! every copy until stopped.

use crate::backend::{self, Backend};
use crate::store;
use std::io::{self, Read};
use std::time::Duration;

/// How often `watch` reads the clipboard. Polling, because `wl-paste --watch` needs the
/// data-control protocol (WSLg's compositor does not offer it) and macOS has no change event a
/// command-line tool can wait on.
const POLL: Duration = Duration::from_millis(500);

/// Records the text on stdin as the newest entry.
pub fn store() -> io::Result<u8> {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text)?;
    store::record(&text)?;
    Ok(0)
}

/// Puts the text on stdin on the clipboard and, unless `record` is false, records it as the newest
/// entry. The clipboard comes first: a history that cannot be written is reported on stderr but
/// does not fail the copy.
pub fn copy(backend: &dyn Backend, record: bool) -> io::Result<u8> {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text)?;
    backend.write(&text)?;
    if record && let Err(e) = store::record(&text) {
        eprintln!("cb: copied, but the history was not updated: {e}");
    }
    Ok(0)
}

/// Prints the clipboard text on stdout, nothing when it is empty or not text.
pub fn paste(backend: &dyn Backend) -> Result<u8, String> {
    if let Some(text) = backend.read()? {
        print!("{text}");
    }
    Ok(0)
}

/// Reads the clipboard every `POLL` and records each new text, until stopped. A failure to reach
/// the clipboard is printed once per distinct message, so the service log shows it without
/// repeating twice a second; recording resumes as soon as the clipboard is reachable again. The
/// backend is detected again after each failure, because a user service can start before WSLg has
/// created its `wayland-0` socket, and the first detection would then stay on the terminal fallback.
pub fn watch(mut backend: Box<dyn Backend>) -> io::Result<u8> {
    // A clipboard that is too slow to poll is only recorded by `cb copy`. The service stays up
    // (it restarts when it exits) and says why once.
    if !backend.can_poll() {
        eprintln!("cb: not watching this clipboard, it is too slow to poll; `cb copy` records");
        loop {
            std::thread::park();
        }
    }

    let mut last = String::new();
    let mut last_error = String::new();
    loop {
        match backend.read() {
            Ok(Some(text)) if text != last => {
                store::record(&text)?;
                last = text;
                last_error.clear();
            }
            Ok(_) => last_error.clear(),
            Err(e) => {
                if e != last_error {
                    eprintln!("cb: {e}");
                    last_error = e;
                }
                backend = backend::detect();
            }
        }
        std::thread::sleep(POLL);
    }
}
