//! Tests for reading `Settings` from a config file.

use super::*;

#[test]
fn a_partial_file_keeps_the_other_defaults() {
    let s: Settings = toml::from_str("font = \"Inter\"\nsize_pt = 12.0\n").unwrap();
    assert_eq!(
        (s.font.as_str(), s.size_pt, s.paper.as_str(), s.justify),
        ("Inter", 12.0, "a4", true)
    );
    assert!(Settings::default().lines().contains("mono=DejaVu Sans Mono"));
}

/// A fresh empty temp folder unique to `name`.
fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("mdexport-settings-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn a_missing_file_gives_the_defaults() {
    let d = tmp("missing");
    assert_eq!(Settings::load_from(&d.join("config.toml")), Ok(Settings::default()));
}

#[test]
fn an_invalid_file_is_an_error_naming_the_file() {
    let d = tmp("invalid");
    let p = d.join("config.toml");
    std::fs::write(&p, "font = = nope\n").unwrap();
    let e = Settings::load_from(&p).unwrap_err();
    assert!(e.contains("config.toml"), "{e}");
}

#[test]
fn an_unreadable_file_is_an_error() {
    // A folder in place of the file cannot be read as text.
    let d = tmp("unreadable");
    let p = d.join("config.toml");
    std::fs::create_dir_all(&p).unwrap();
    assert!(Settings::load_from(&p).is_err());
}
