//! Tests for the command palette.

use super::*;

#[test]
fn a_palette_without_pick_says_what_is_missing() {
    let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert_eq!(spawn_problem(&missing), "the command palette needs `pick` on PATH");

    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(spawn_problem(&denied).starts_with("could not start `pick`"));
}
