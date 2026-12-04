//! Tests for popup drawing.

use super::*;
use crate::Theme;

/// A buffer over `area` filled with `x`, so what a popup clears or leaves shows.
fn filled(area: Rect) -> Buffer {
    let mut buf = Buffer::empty(area);
    let row = "x".repeat(usize::from(area.width));
    for y in area.top()..area.bottom() {
        buf.set_string(area.x, y, &row, ratatui::style::Style::new());
    }
    buf
}

#[test]
fn a_sized_popup_is_centred_in_the_area() {
    let theme = Theme::default();
    let cx = Context::new(&theme);
    let area = Rect::new(0, 0, 80, 24);
    let rect = Popup::new("t").size(40, 10).rect(&cx, area);
    assert_eq!(rect, Rect::new(20, 7, 40, 10));
}

#[test]
fn a_popup_is_cut_to_a_small_area() {
    let theme = Theme::default();
    let cx = Context::new(&theme);
    let area = Rect::new(2, 1, 30, 8);
    assert_eq!(Popup::new("t").size(44, 20).rect(&cx, area), area);
}

#[test]
fn an_unsized_popup_takes_the_themes_percent_of_the_area() {
    let theme = Theme::default();
    let cx = Context::new(&theme);
    let area = Rect::new(0, 0, 100, 40);
    let rect = Popup::room(&cx, area);
    let percent = theme.layout.popup_percent.clamp(10, 100);
    assert_eq!((rect.width, rect.height), (100 * percent / 100, 40 * percent / 100));
    assert_eq!(rect.x, (100 - rect.width) / 2);
    assert_eq!(Popup::new("t").rect(&cx, area), rect);
}

#[test]
fn drawing_clears_the_popup_and_returns_its_content_inside() {
    let theme = Theme::default();
    let cx = Context::still(&theme);
    let area = Rect::new(0, 0, 40, 12);
    let mut buf = filled(area);
    let inner = Popup::new("t").size(20, 6).draw(&cx, area, &mut buf).expect("drawn");
    let rect = Rect::new(10, 3, 20, 6);
    assert!(inner.width < rect.width && inner.height < rect.height, "inside the border");
    assert_eq!(rect.intersection(inner), inner);
    assert_eq!(buf[(inner.x, inner.y)].symbol(), " ", "the cells under the popup are cleared");
    assert_eq!(buf[(0, 0)].symbol(), "x", "what is behind the popup stays");
}

#[test]
fn a_popup_below_its_minimum_size_draws_nothing() {
    let theme = Theme::default();
    let cx = Context::still(&theme);
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = filled(area);
    let before = buf.clone();
    assert_eq!(Popup::new("t").size(20, 5).min_size(30, 6).draw(&cx, area, &mut buf), None);
    assert_eq!(buf, before);
}

#[test]
fn the_room_is_centred_and_follows_the_percent_token() {
    let mut t = Theme::default();
    assert_eq!(t.layout.popup_percent, 90);
    let p = Popup::room(&Context::new(&t), Rect::new(0, 0, 100, 50));
    assert_eq!((p.x, p.y, p.width, p.height), (5, 2, 90, 45));
    t.layout.popup_percent = 100;
    assert_eq!(Popup::room(&Context::new(&t), Rect::new(0, 0, 100, 50)), Rect::new(0, 0, 100, 50));
    t.layout.popup_percent = 50;
    let q = Popup::room(&Context::new(&t), Rect::new(4, 2, 101, 51));
    assert_eq!((q.width, q.height), (50, 25));
    assert!(q.x >= 4 && q.right() <= 105 && q.y >= 2 && q.bottom() <= 53);
    // Out-of-range values are clamped, never larger than the area.
    t.layout.popup_percent = 500;
    assert_eq!(Popup::room(&Context::new(&t), Rect::new(0, 0, 30, 10)), Rect::new(0, 0, 30, 10));
}
