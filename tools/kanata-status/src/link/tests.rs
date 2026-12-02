//! Tests for reading the daemon's JSON lines.

use super::*;
use std::io::Write;
use std::net::TcpListener;
use std::sync::Mutex;

#[test]
fn reads_a_daemon_line_with_or_without_keys() {
    let s: State = serde_json::from_str(
        r#"{"layer":"nav","mods":["ctrl"],"keys":["lctl","a"],"kanata":true}"#,
    )
    .unwrap();
    assert_eq!(s.keys, ["lctl", "a"]);
    let old: State = serde_json::from_str(r#"{"layer":"main","mods":[],"kanata":true}"#).unwrap();
    assert!(old.keys.is_empty());
}

#[test]
fn a_bad_line_is_skipped_and_the_good_ones_still_arrive() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut conn, _) = listener.accept().unwrap();
        conn.write_all(b"not json\n{\"layer\":\"nav\"}\n{\"layer\":\"main\"}\n").unwrap();
    });

    let stream = TcpStream::connect(addr).unwrap();
    let layers = Mutex::new(Vec::new());
    let alive = read_states(stream, &|event| {
        if let Event::State(state) = event {
            layers.lock().unwrap().push(state.layer);
        }
        true
    });
    server.join().unwrap();

    assert!(alive);
    assert_eq!(*layers.lock().unwrap(), ["nav", "main"]);
}

#[test]
fn reading_stops_when_nobody_listens() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut conn, _) = listener.accept().unwrap();
        conn.write_all(b"{\"layer\":\"nav\"}\n").unwrap();
    });

    let stream = TcpStream::connect(addr).unwrap();
    let alive = read_states(stream, &|_| false);
    server.join().unwrap();

    assert!(!alive);
}
