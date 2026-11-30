//! Tests for the viewer screen, drawn into a buffer.

use super::*;
use app::NoHost;
use ui::Theme;

/// A log of six lines: three levels, one stack trace line.
fn log() -> Vec<String> {
    [
        "2026-11-29 INFO started",
        "2026-11-29 DEBUG cache warm",
        "2026-11-29 ERROR boom",
        "    at main.rs:1",
        "2026-11-29 WARN slow",
        "2026-11-29 INFO done",
    ]
    .map(String::from)
    .to_vec()
}

/// The viewer drawn into `width` by `height`, one string per line.
fn drawn(viewer: &mut Viewer, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let cx = ui::Context::new(&theme);
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    viewer.render(&cx, area, &mut buf);
    (0..height)
        .map(|y| {
            (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>().trim_end().to_string()
        })
        .collect()
}

/// A viewer over `log()` with the cursor on the first line.
fn viewer() -> Viewer {
    Viewer::new(Source::from_lines("app.log", log()), true)
}

#[test]
fn it_opens_on_the_newest_line_and_follows() {
    let mut viewer = Viewer::new(Source::from_lines("app.log", log()), false);
    assert_eq!(viewer.selected_line(), Some(5));
    assert!(drawn(&mut viewer, 60, 12).iter().any(|l| l.contains("following")));
}

#[test]
fn rows_show_the_level_and_the_text() {
    let mut viewer = viewer();
    let screen = drawn(&mut viewer, 60, 12).join("\n");
    assert!(screen.contains("ERROR") && screen.contains("2026-11-29 ERROR boom"));
    assert!(screen.contains("6 lines"));
}

#[test]
fn the_level_filter_keeps_serious_lines_and_the_trace_under_an_error() {
    let mut viewer = viewer();
    viewer.run_command("level.next", &mut NoHost); // debug
    viewer.run_command("level.next", &mut NoHost); // info
    viewer.run_command("level.next", &mut NoHost); // warn
    assert_eq!(viewer.shown, Some(vec![2, 3, 4]));
    let screen = drawn(&mut viewer, 60, 12).join("\n");
    assert!(screen.contains("3 of 6 lines") && screen.contains("level warn+"));
    assert!(!screen.contains("started"));
    viewer.run_command("level.all", &mut NoHost);
    assert_eq!(viewer.shown, None);
}

#[test]
fn the_filter_keeps_the_cursor_on_its_line() {
    let mut viewer = viewer();
    viewer.select_line(4);
    viewer.set_min_level(Level::Warn);
    assert_eq!(viewer.selected_line(), Some(4));
}

#[test]
fn search_jumps_to_matches_and_wraps() {
    let mut viewer = viewer();
    viewer.search = Search::new("info");
    viewer.find(true, true);
    assert_eq!(viewer.selected_line(), Some(0));
    viewer.run_command("search.next", &mut NoHost);
    assert_eq!(viewer.selected_line(), Some(5));
    viewer.run_command("search.next", &mut NoHost);
    assert_eq!(viewer.selected_line(), Some(0));
    viewer.run_command("search.prev", &mut NoHost);
    assert_eq!(viewer.selected_line(), Some(5));
}

#[test]
fn a_search_with_no_match_says_so_and_stays_put() {
    let mut viewer = viewer();
    viewer.search = Search::new("zzz");
    viewer.find(true, false);
    assert_eq!(viewer.selected_line(), Some(0));
    assert!(viewer.message.as_ref().is_some_and(|m| m.text.contains("zzz")));
}

#[test]
fn moving_up_stops_following_and_the_bottom_starts_it() {
    let mut viewer = Viewer::new(Source::from_lines("app.log", log()), false);
    viewer.move_by(-1);
    assert!(!viewer.is_following);
    viewer.move_to_bottom();
    assert!(viewer.is_following);
}

#[test]
fn new_lines_move_a_following_cursor_and_leave_a_reading_one() {
    let mut viewer = Viewer::new(Source::from_lines("a", log()), false);
    viewer.source = Source::from_lines("a", [log(), vec!["ERROR late".into()]].concat());
    viewer.extend(6);
    assert_eq!(viewer.selected_line(), Some(6));

    viewer.move_by(-3);
    viewer.source = Source::from_lines("a", [log(), vec!["x".into(), "y".into()]].concat());
    viewer.extend(7);
    assert_eq!(viewer.selected_line(), Some(3));
}

#[test]
fn new_lines_join_a_filtered_view_only_when_they_pass() {
    let mut viewer = viewer();
    viewer.set_min_level(Level::Warn);
    viewer.source =
        Source::from_lines("a", [log(), vec!["INFO quiet".into(), "ERROR loud".into()]].concat());
    viewer.extend(6);
    assert_eq!(viewer.shown, Some(vec![2, 3, 4, 7]));
}

#[test]
fn a_screen_too_small_draws_nothing() {
    let mut viewer = viewer();
    assert!(drawn(&mut viewer, 10, 3).iter().all(String::is_empty));
}

#[test]
fn an_empty_log_says_so() {
    let mut viewer = Viewer::new(Source::from_lines("a", vec![]), false);
    assert!(drawn(&mut viewer, 60, 12).iter().any(|l| l.contains("no lines yet")));
}
