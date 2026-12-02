//! The connection to `kb daemon`: one JSON object per line, sent on connect and on every change.

use serde::Deserialize;
use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

/// One snapshot of the keyboard as `kb daemon` reports it. Missing fields fall back to empty, so
/// older daemons that omit a field still parse.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct State {
    /// Active kanata layer; empty while kanata is unreachable.
    pub layer: String,

    /// Held modifiers: `ctrl`, `shift`, `alt`, `meta`.
    pub mods: Vec<String>,

    /// Held keys by kanata name, in press order.
    pub keys: Vec<String>,

    /// Whether the daemon is connected to kanata.
    pub kanata: bool,
}

/// What the link tells the app: a new state, or that the daemon is gone.
pub enum Event {
    State(State),

    /// The daemon went away; the link keeps retrying.
    Down,
}

/// Follows the daemon at `addr` on a thread, reconnecting forever; `send` returns false once
/// nobody listens any more.
pub fn follow(addr: String, send: impl Fn(Event) -> bool + Send + 'static) {
    thread::spawn(move || {
        loop {
            match TcpStream::connect(&addr) {
                Ok(stream) => {
                    if let Err(e) = stream.set_nodelay(true) {
                        log::debug!("could not set TCP_NODELAY on the daemon link: {e}");
                    }
                    if !read_states(stream, &send) {
                        return;
                    }
                }
                Err(e) => log::debug!("cannot connect to the daemon at {addr}: {e}"),
            }
            if !send(Event::Down) {
                return;
            }
            thread::sleep(Duration::from_secs(2));
        }
    });
}

/// How many unreadable daemon lines are logged per connection; the rest are counted, not logged.
const LOGGED_BAD_LINES: usize = 3;

/// Reads the daemon's lines from `stream` and sends each state; false once `send` says nobody
/// listens. A line that does not parse is logged (the first few) and skipped; a read error ends
/// the connection and is logged.
fn read_states(stream: TcpStream, send: &impl Fn(Event) -> bool) -> bool {
    let mut bad = 0usize;
    for line in BufReader::new(stream).lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                log::warn!("reading from the daemon failed: {e}");
                break;
            }
        };
        match serde_json::from_str(&line) {
            Ok(state) => {
                if !send(Event::State(state)) {
                    return false;
                }
            }
            Err(e) => {
                bad += 1;
                if bad <= LOGGED_BAD_LINES {
                    log::warn!("bad daemon line: {e}");
                }
            }
        }
    }
    if bad > LOGGED_BAD_LINES {
        log::warn!("{} more bad daemon lines were not logged", bad - LOGGED_BAD_LINES);
    }
    true
}

/// Tests for reading the daemon's JSON lines.
#[cfg(test)]
mod tests;
