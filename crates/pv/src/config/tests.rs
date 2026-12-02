//! Tests for reading the config file.

use super::*;

/// A fresh empty temp folder unique to `name`.
fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pv-config-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn a_missing_file_gives_the_defaults() {
    let d = tmp("missing");
    let config = Config::load_from(&d.join("config.toml")).unwrap();
    assert!(config.git);
}

#[test]
fn a_valid_file_is_read() {
    let d = tmp("valid");
    let p = d.join("config.toml");
    std::fs::write(&p, "git = false\n").unwrap();
    assert!(!Config::load_from(&p).unwrap().git);
}

#[test]
fn an_invalid_file_is_an_error_naming_the_file() {
    let d = tmp("invalid");
    let p = d.join("config.toml");
    std::fs::write(&p, "git = = nope\n").unwrap();
    let e = Config::load_from(&p).unwrap_err();
    assert!(e.contains("config.toml"), "{e}");
}

#[test]
fn an_unreadable_file_is_an_error() {
    // A folder in place of the file cannot be read as text.
    let d = tmp("unreadable");
    let p = d.join("config.toml");
    std::fs::create_dir_all(&p).unwrap();
    assert!(Config::load_from(&p).is_err());
}
