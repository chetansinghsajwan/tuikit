//! Tests for the file facts.

use super::*;

#[test]
fn a_zero_byte_makes_a_file_binary() {
    let dir = std::env::temp_dir().join(format!("utils-file-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let text = dir.join("text");
    let binary = dir.join("binary");
    std::fs::write(&text, "hello\n").unwrap();
    std::fs::write(&binary, [b'a', 0, b'b']).unwrap();

    assert!(is_text(&text));
    assert!(!is_text(&binary));
    assert!(!is_text(&dir.join("missing")));

    std::fs::remove_dir_all(&dir).unwrap();
}
