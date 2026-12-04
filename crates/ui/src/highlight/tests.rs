//! Tests for the bar of a highlighted row.

use super::*;
use crate::Theme;

#[test]
fn hovered_beats_tint_and_plain_rows_have_no_background() {
    let t = Theme::default();
    assert!(bar(&t, true, Some(Color::Red)).bg.is_some());
    assert_ne!(bar(&t, true, None).bg, bar(&t, false, Some(Color::Red)).bg);
    assert_eq!(bar(&t, false, None).bg, None);
}
