//! Tests for the monitor screen, drawn into a buffer.

use super::*;
use ratatui::buffer::Buffer;
use ui::Theme;

/// The text of every line of `buf`, trailing blanks trimmed.
fn lines(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .map(|l| l.trim_end().to_string())
        .collect()
}

/// The monitor drawn into `width` by `height`, or `None` when the sandbox hides the machine.
fn drawn(width: u16, height: u16) -> Option<Vec<String>> {
    let _ = ui::config::init_default();
    let mut monitor = Monitor::new(Duration::from_secs(1), &[]).ok()?;
    let theme = Theme::default();
    let cx = ui::Context::new(&theme);
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    monitor.render(&cx, area, &mut buf);
    if std::env::var_os("SM_SHOW").is_some() {
        println!("{}", lines(&buf).join("\n"));
    }
    Some(lines(&buf))
}

#[test]
fn pane_titles_are_only_their_names() {
    let Some(screen) = drawn(140, 40) else { return };
    let text = screen.join("\n");
    for title in ["cpu", "memory", "network", "sensors", "processes"] {
        assert!(text.contains(&format!("─ {title} ─")), "{title} titles its pane, alone");
    }
    assert!(screen.iter().any(|l| l.contains(" processes  ") || l.ends_with(" processes")));
}

#[test]
fn a_reading_the_machine_lacks_still_has_its_row() {
    let Some(screen) = drawn(140, 40) else { return };
    let text = screen.join("\n");
    // Present or not, the battery and the temperatures keep a row; a missing one reads `n/a`.
    assert!(text.contains("battery"));
    assert!(text.contains("temperature") || text.contains('°'));
}

/// The monitor with the cursor on the first process and its details open, drawn.
fn drawn_details(width: u16, height: u16) -> Option<Vec<String>> {
    let _ = ui::config::init_default();
    let mut monitor = Monitor::new(Duration::from_secs(1), &[]).ok()?;
    let theme = Theme::default();
    let cx = ui::Context::new(&theme);
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    monitor.render(&cx, area, &mut buf);
    let mut host = app::NoHost;
    monitor.run_command("proc.details", &mut host);
    monitor.render(&cx, area, &mut buf);
    if std::env::var_os("SM_SHOW").is_some() {
        println!("{}", lines(&buf).join("\n"));
    }
    Some(lines(&buf))
}

#[test]
fn the_details_of_a_process_open_in_a_popup_and_close_with_escape() {
    let Some(screen) = drawn_details(140, 40) else { return };
    let text = screen.join("\n");
    for field in ["pid", "user", "state", "running", "memory", "command"] {
        assert!(text.contains(field), "{field} is in the popup");
    }
    assert!(text.contains("esc close"));
}

#[test]
fn processes_show_their_user() {
    let Some(screen) = drawn(140, 40) else { return };
    assert!(screen.iter().any(|l| l.contains("USER")), "{screen:#?}");
}

#[test]
fn the_sensors_pane_keeps_a_row_for_the_gpu_and_the_network_names_its_overlap() {
    let Some(screen) = drawn(140, 40) else { return };
    let text = screen.join("\n");
    assert!(text.contains("gpu memory"), "the card has its rows, `n/a` or not");
    assert!(text.contains("█ both"), "the legend names the overlap color");
}

/// The monitor on tab `index`, drawn into `width` by `height`, or `None` when the sandbox hides the
/// machine.
fn drawn_tab(index: usize, width: u16, height: u16) -> Option<Vec<String>> {
    let _ = ui::config::init_default();
    let mut monitor = Monitor::new(Duration::from_secs(1), &[]).ok()?;
    monitor.tab_select(index);
    let theme = Theme::default();
    let cx = ui::Context::new(&theme);
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    monitor.render(&cx, area, &mut buf);
    if std::env::var_os("SM_SHOW").is_some() {
        println!("{}", lines(&buf).join("\n"));
    }
    Some(lines(&buf))
}

#[test]
fn the_strip_names_every_tab_and_the_overview_is_first() {
    let Some(screen) = drawn(140, 40) else { return };
    for label in ["1 Overview", "2 CPU", "3 Memory", "4 Network", "5 Sensors", "6 Processes"] {
        assert!(screen[0].contains(label), "{label} is on the strip: {}", screen[0]);
    }
}

#[test]
fn a_pane_tab_shows_that_pane_alone() {
    let titles = ["cpu", "memory", "network", "sensors", "processes"];
    for (i, shown) in titles.iter().enumerate() {
        let Some(screen) = drawn_tab(i + 1, 140, 40) else { return };
        let text = screen.join("\n");
        assert!(text.contains(&format!("─ {shown} ─")), "{shown} fills its tab");
        for other in titles.iter().filter(|t| *t != shown) {
            assert!(!text.contains(&format!("─ {other} ─")), "{other} is not on the {shown} tab");
        }
    }
}

#[test]
fn tabs_wrap_around_and_the_process_keys_wait_for_a_screen_with_processes() {
    let Ok(mut monitor) = Monitor::new(Duration::from_secs(1), &[]) else { return };
    monitor.tab_prev();
    assert_eq!(monitor.tab, Tab::Processes);
    monitor.tab_next();
    assert_eq!(monitor.tab, Tab::Overview);
    monitor.tab_select(1);
    let mut host = app::NoHost;
    monitor.run_command("proc.details", &mut host);
    assert!(matches!(monitor.mode, Mode::Normal), "no list to open details on in the CPU tab");
    monitor.run_command("panel.cpu", &mut host);
    assert!(monitor.panels.is_shown(Panel::Cpu), "panels are toggled on the overview only");
    monitor.tab_select(5);
    monitor.run_command("proc.details", &mut host);
    assert!(matches!(monitor.mode, Mode::Details(_)));
}

#[test]
fn the_tabs_show_the_detail_the_overview_has_no_room_for() {
    let Some(network) = drawn_tab(3, 140, 40) else { return };
    let text = network.join("\n");
    for header in ["INTERFACE", "RECEIVED", "SENT"] {
        assert!(text.contains(header), "{header} heads the interface table");
    }
    let Some(cpu) = drawn_tab(1, 140, 40) else { return };
    assert!(cpu.join("\n").contains(" cores"), "the CPU tab counts the cores");
    let Some(memory) = drawn_tab(2, 140, 40) else { return };
    assert!(memory.join("\n").contains("available"), "the memory tab says what is available");
    let Some(overview) = drawn(140, 40) else { return };
    assert!(
        !overview.join("\n").contains("INTERFACE"),
        "the overview keeps its panes as they were"
    );
}

/// The core count the CPU tab states ("16 cores"), or `None` when it says none.
fn stated_core_count(screen: &[String]) -> Option<usize> {
    screen.iter().find_map(|row| {
        let end = row.find(" cores")?;
        row[..end].rsplit(' ').next()?.parse().ok()
    })
}

#[test]
fn the_cpu_tab_draws_a_graph_per_core_when_there_is_room() {
    let Some(tall) = drawn_tab(1, 140, 60) else { return };
    let Some(short) = drawn_tab(1, 140, 12) else { return };
    // A machine with few cores fits their graphs even in a short pane, so there is no fallback to
    // compare. The cut-off itself is tested with a fixed core count in `panes::cores::tests`.
    if stated_core_count(&tall).is_none_or(|count| count < 8) {
        return;
    }
    // A bar is a row of heavy and light lines inside the pane's border.
    let has_bars = |screen: &[String]| {
        screen
            .iter()
            .any(|row| row.starts_with('\u{2502}') && row.contains("\u{2500}\u{2500}\u{2500}"))
    };
    assert!(!has_bars(&tall), "graphs, not bars, when tall");
    assert!(has_bars(&short), "bars when there is no room");
}
