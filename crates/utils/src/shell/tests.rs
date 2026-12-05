//! Tests for shell quoting.

use super::*;

#[test]
fn quoting_round_trips_through_sh() {
    for s in ["plain", "with space", "it's", "a\"b$c`d", "new\nline", "", "--flag=1"] {
        let out = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!("printf %s {}", quote(s)))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), s, "{s:?}");
    }
}
