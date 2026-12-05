//! Tests for the viewer screen, drawn into a buffer.

use super::*;
use app::NoHost;
use ui::Theme;

/// A log of five records in six lines: three levels, and a stack trace line in the third.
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
fn it_opens_on_the_newest_log_and_follows() {
    let mut viewer = Viewer::new(Source::from_lines("app.log", log()), false);
    assert_eq!(viewer.selected_record(), Some(4));
    assert!(drawn(&mut viewer, 60, 12).iter().any(|l| l.contains("following")));
}

#[test]
fn rows_show_the_serial_number_the_level_and_the_text() {
    let mut viewer = viewer();
    let screen = drawn(&mut viewer, 60, 12).join("\n");
    assert!(screen.contains("ERROR") && screen.contains("2026-11-29 ERROR boom at main.rs:1"));
    assert!(screen.contains("5 logs"));
}

#[test]
fn the_level_filter_keeps_serious_logs_and_their_stack_trace() {
    let mut viewer = viewer();
    viewer.run_command("level.warn", &mut NoHost);
    assert_eq!(viewer.shown, Some(vec![2, 3]));
    let screen = drawn(&mut viewer, 60, 12).join("\n");
    assert!(screen.contains("2 of 5 logs") && screen.contains("level warn+"));
    assert!(!screen.contains("started"));
    viewer.run_command("level.all", &mut NoHost);
    assert_eq!(viewer.shown, None);
}

#[test]
fn the_filter_keeps_the_cursor_on_its_log() {
    let mut viewer = viewer();
    viewer.select_record(3);
    viewer.set_min_level(Level::Warn);
    assert_eq!(viewer.selected_record(), Some(3));
}

#[test]
fn search_jumps_to_matches_and_wraps() {
    let mut viewer = viewer();
    viewer.search = Search::new("info");
    viewer.find(true, true);
    assert_eq!(viewer.selected_record(), Some(0));
    viewer.run_command("search.next", &mut NoHost);
    assert_eq!(viewer.selected_record(), Some(4));
    viewer.run_command("search.next", &mut NoHost);
    assert_eq!(viewer.selected_record(), Some(0));
    viewer.run_command("search.prev", &mut NoHost);
    assert_eq!(viewer.selected_record(), Some(4));
}

#[test]
fn a_search_with_no_match_says_so_and_stays_put() {
    let mut viewer = viewer();
    viewer.search = Search::new("zzz");
    viewer.find(true, false);
    assert_eq!(viewer.selected_record(), Some(0));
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
fn new_logs_move_a_following_cursor_and_leave_a_reading_one() {
    let mut viewer = Viewer::new(Source::from_lines("a", log()), false);
    viewer.source = Source::from_lines("a", [log(), vec!["ERROR late".into()]].concat());
    viewer.extend(5);
    assert_eq!(viewer.selected_record(), Some(5));

    viewer.move_by(-3);
    viewer.source = Source::from_lines("a", [log(), vec!["x".into(), "y".into()]].concat());
    viewer.extend(6);
    assert_eq!(viewer.selected_record(), Some(2));
}

#[test]
fn new_logs_join_a_filtered_view_only_when_they_pass() {
    let mut viewer = viewer();
    viewer.set_min_level(Level::Warn);
    viewer.source =
        Source::from_lines("a", [log(), vec!["INFO quiet".into(), "ERROR loud".into()]].concat());
    viewer.extend(5);
    assert_eq!(viewer.shown, Some(vec![2, 3, 6]));
}

#[test]
fn a_screen_too_small_draws_nothing() {
    let mut viewer = viewer();
    assert!(drawn(&mut viewer, 10, 3).iter().all(String::is_empty));
}

#[test]
fn an_empty_log_says_so() {
    let mut viewer = Viewer::new(Source::from_lines("a", vec![]), false);
    assert!(drawn(&mut viewer, 60, 12).iter().any(|l| l.contains("no logs yet")));
}

#[test]
fn a_stamped_log_shows_the_time_and_the_subject_and_leaves_them_out_of_the_message() {
    let lines = [
        "2026-12-04 12:33:25.510 INFO  app: fe starts",
        "2026-12-04T12:36:50.591 helix_lsp::transport [ERROR] server cancelled",
        "    stray continuation",
    ];
    let mut viewer =
        Viewer::new(Source::from_lines("fe.log", lines.map(String::from).to_vec()), true);
    viewer.zone = jiff::tz::TimeZone::UTC;
    let screen = drawn(&mut viewer, 100, 12);
    let row = screen.iter().find(|l| l.contains("server cancelled")).expect("the row is drawn");
    assert!(row.contains("12-04 12:36:50.591") && row.contains("helix_lsp::transport"));
    assert!(row.contains("ERROR") && !row.contains("[ERROR]"));
    assert!(row.contains("server cancelled stray continuation"));
    assert!(screen.iter().any(|l| l.contains("TIME") && l.contains("SUBJECT")));
}

#[test]
fn a_log_without_stamps_or_subjects_has_no_such_columns() {
    let mut viewer = viewer();
    let screen = drawn(&mut viewer, 80, 12).join("\n");
    assert!(!screen.contains("TIME") && !screen.contains("SUBJECT"));
}

/// A viewer over stamped logs a second apart, shown in UTC.
fn stamped_viewer() -> Viewer {
    let lines = [
        "2026-12-04 12:00:00.000 INFO  app: one",
        "2026-12-04 12:00:01.250 INFO  app: two",
        "2026-12-04 12:00:03.250 WARN  app: three",
    ];
    let mut viewer =
        Viewer::new(Source::from_lines("a.log", lines.map(String::from).to_vec()), true);
    viewer.zone = jiff::tz::TimeZone::UTC;
    viewer
}

#[test]
fn the_relative_column_counts_from_now_unless_told_otherwise() {
    let mut viewer = stamped_viewer();
    let screen = drawn(&mut viewer, 110, 12).join("\n");
    assert!(screen.contains("RELATIVE") && screen.contains("relative to now"));
    assert!(screen.contains("ago"));

    viewer.run_command("relative.previous", &mut NoHost);
    let screen = drawn(&mut viewer, 110, 12);
    let row = |text: &str| screen.iter().find(|l| l.contains(text)).expect("the row").clone();
    assert!(screen.join("\n").contains("relative to previous log"));
    assert!(row("two").contains("+1.2s"));
    assert!(row("three").contains("+2.0s"));
}

#[test]
fn the_relative_column_can_count_from_a_typed_time() {
    let mut viewer = stamped_viewer();
    viewer.submit(Ask::RelativeAt, "2026-12-04 12:00:01");
    let screen = drawn(&mut viewer, 110, 12);
    let row = |text: &str| screen.iter().find(|l| l.contains(text)).expect("the row").clone();
    assert!(row("one").contains("-1.0s") && row("three").contains("+2.2s"));

    viewer.submit(Ask::RelativeAt, "later");
    assert!(viewer.message.as_ref().is_some_and(|m| m.text.contains("not a time")));
}

#[test]
fn the_columns_can_be_hidden_and_the_zone_changed() {
    let mut viewer = stamped_viewer();
    viewer.submit(Ask::Zone, "+05:30");
    let screen = drawn(&mut viewer, 110, 12).join("\n");
    assert!(screen.contains("12-04 17:30:00.000"));

    viewer.run_command("relative.toggle", &mut NoHost);
    viewer.run_command("time.toggle", &mut NoHost);
    let screen = drawn(&mut viewer, 110, 12).join("\n");
    assert!(!screen.contains("RELATIVE") && !screen.contains("TIME"));

    viewer.submit(Ask::Zone, "Mars/Olympus");
    assert!(viewer.message.as_ref().is_some_and(|m| m.text.contains("Mars/Olympus")));
}

#[test]
fn each_level_key_filters_to_that_level_and_all_shows_everything() {
    let mut viewer = viewer();
    for (id, count) in
        [("level.error", 1), ("level.warn", 2), ("level.info", 4), ("level.debug", 5)]
    {
        viewer.run_command(id, &mut NoHost);
        assert_eq!(viewer.count(), count, "{id}");
    }
    viewer.run_command("level.trace", &mut NoHost);
    assert_eq!(viewer.count(), 5);
    viewer.run_command("level.all", &mut NoHost);
    assert_eq!(viewer.shown, None);
}

#[test]
fn go_to_a_serial_number_jumps_there_and_says_when_it_is_hidden_or_wrong() {
    let mut viewer = viewer();
    viewer.submit(Ask::GoSerial, "4");
    assert_eq!(viewer.selected_record(), Some(3));

    viewer.set_min_level(Level::Error);
    viewer.submit(Ask::GoSerial, "1");
    assert!(viewer.message.as_ref().is_some_and(|m| m.text.contains("hidden")));

    viewer.submit(Ask::GoSerial, "99");
    assert!(viewer.message.as_ref().is_some_and(|m| m.text.contains("not a serial number")));
}

#[test]
fn go_to_a_time_jumps_to_the_first_log_at_or_after_it() {
    let mut viewer = stamped_viewer();
    viewer.submit(Ask::GoTime, "2026-12-04 12:00:01");
    assert_eq!(viewer.selected_record(), Some(1));
    viewer.submit(Ask::GoTime, "2026-12-04 12:00:03.250");
    assert_eq!(viewer.selected_record(), Some(2));
    viewer.submit(Ask::GoTime, "2026-12-04 11:00:00");
    assert_eq!(viewer.selected_record(), Some(0));
    viewer.submit(Ask::GoTime, "2027-01-01 00:00:00");
    assert_eq!(viewer.selected_record(), Some(2));
    assert!(viewer.message.as_ref().is_some_and(|m| m.text.contains("before that time")));
}

#[test]
fn the_preview_is_off_until_asked_and_shows_the_whole_log_wrapped() {
    let long = "word ".repeat(30);
    let lines = [
        format!("2026-12-04 12:00:00.000 WARN  app: {long}"),
        "2026-12-04 12:00:01.000 INFO  app: short".to_string(),
    ];
    let mut viewer = Viewer::new(Source::from_lines("a.log", lines.to_vec()), true);
    viewer.zone = jiff::tz::TimeZone::UTC;
    let has_preview = |screen: &[String]| screen.iter().any(|l| l.contains("#1 "));
    assert!(!has_preview(&drawn(&mut viewer, 60, 30)));

    viewer.run_command("view.preview", &mut NoHost);
    let screen = drawn(&mut viewer, 60, 30);
    assert!(has_preview(&screen));
    assert!(screen.iter().any(|l| l.contains("2026-12-04 12:00:00.000") && l.contains("WARN")));
    let wrapped = screen.iter().filter(|l| l.trim_matches('│').trim().starts_with("word")).count();
    assert!(wrapped >= 3, "the 150 characters of the message wrap over several lines");

    viewer.run_command("view.preview", &mut NoHost);
    assert!(!has_preview(&drawn(&mut viewer, 60, 30)));
}

#[test]
fn a_small_screen_keeps_the_list_and_leaves_the_preview_out() {
    let mut viewer = viewer();
    viewer.run_command("view.preview", &mut NoHost);
    assert!(!drawn(&mut viewer, 60, 14).iter().any(|l| l.contains("#1 ")));
}
