//! Tests for opening a file with a command.

use super::*;

#[test]
fn an_empty_command_is_an_error() {
    assert!(with_command("  ", Path::new("/tmp/x")).is_err());
}

#[test]
fn the_editor_comes_from_the_environment_only() {
    // The only test that touches `EDITOR`, so it cannot race another one.
    unsafe { std::env::set_var("EDITOR", "hx") };
    assert_eq!(editor(), Ok("hx".to_string()));
    unsafe { std::env::set_var("EDITOR", " ") };
    assert!(editor().is_err());
    unsafe { std::env::remove_var("EDITOR") };
    assert!(editor().is_err());
}

#[test]
fn the_system_opener_is_always_offered() {
    assert!(openers().iter().any(|o| o.command == system_opener()));
}

#[test]
fn a_failing_command_is_an_error() {
    assert!(with_command("false", Path::new("/tmp/x")).is_err());
    assert!(with_command("true", Path::new("/tmp/x")).is_ok());
}

#[test]
fn the_system_opener_is_the_one_of_the_platform() {
    assert_eq!(system_opener(), if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
}

#[test]
fn opening_a_missing_path_is_an_error() {
    let missing = Path::new("/tmp/tuikit-op-no-such-path");
    assert!(auto(missing).unwrap_err().contains("does not exist"));
}
