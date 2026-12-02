//! Tests for the preview entry points: text, folders, git marks, focus, commits, diffs and
//! Markdown.

use super::*;
use ratatui::text::Line;
use std::fs;
use std::path::Path;
use ui::Theme;

/// The lines of the preview of `source` in the room `opts` gives, with no switches set.
fn rendered(source: Source, opts: &Options) -> Result<Vec<ratatui::text::Line<'static>>, Error> {
    preview(source, &ui::Context::new(&Theme::default()), opts, &View::default()).map(|p| p.lines)
}

/// A fresh empty temp folder unique to `name`.
fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pv-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn text_has_gutter_and_respects_height() {
    let d = tmp("text");
    let f = d.join("a.rs");
    fs::write(&f, "fn main() {}\nlet x = 1;\nlet y = 2;\n").unwrap();
    let lines = rendered(
        Source::Path(&f),
        &Options { width: None, height: Some(2), git: false, focus: None },
    )
    .unwrap();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].spans[0].content.contains('1'));
}

#[test]
fn code_shows_indent_guides_also_through_blank_lines() {
    let d = tmp("guides");
    let f = d.join("a.rs");
    fs::write(&f, "fn main() {\n    if x {\n        y();\n\n        z();\n    }\n}\n").unwrap();
    let lines =
        rendered(Source::Path(&f), &Options { width: None, height: None, git: false, focus: None })
            .unwrap();
    let t: Vec<String> = lines.iter().map(flat).collect();
    assert!(t[2].contains("│   │   y();"), "{t:?}");
    assert!(t[3].contains('│'), "a blank line inside the block keeps the guides: {t:?}");
    assert!(!t[0].contains('│') && !t[6].contains('│'), "{t:?}");
}

#[test]
fn binary_is_unsupported() {
    let d = tmp("bin");
    let f = d.join("b");
    fs::write(&f, [0u8, 1, 2, 3]).unwrap();
    assert!(matches!(rendered(Source::Path(&f), &Options::default()), Err(Error::Unsupported(_))));
}

#[test]
fn dir_lists_dirs_first_and_caps_children() {
    let d = tmp("dir");
    fs::write(d.join("z.txt"), "x").unwrap();
    fs::create_dir(d.join("sub")).unwrap();
    for n in ["1", "2", "3", "4"] {
        fs::write(d.join("sub").join(n), "x").unwrap();
    }
    let text = |h| -> Vec<String> {
        rendered(Source::Path(&d), &Options { width: None, height: h, git: false, focus: None })
            .unwrap()
            .iter()
            .map(flat)
            .collect()
    };
    // Room for everything: all three files show, no marker.
    let all = text(None);
    assert!(all[0].contains("sub") && all.last().unwrap().contains("z.txt"), "{all:?}");
    assert_eq!(all.len(), 6, "{all:?}");
    assert!(!all.iter().any(|l| l.contains('…')));
    // Too little room: two entries under the folder, then how many more.
    let few = text(Some(5));
    assert!(few.len() <= 5 && few.iter().any(|l| l.contains("… 2 more")), "{few:?}");
    assert!(few.last().unwrap().contains("z.txt"), "{few:?}");
}

#[test]
fn deeper_levels_show_when_there_is_room_and_fewer_when_not() {
    let d = tmp("deep");
    for p in ["a/b", "a/c"] {
        fs::create_dir_all(d.join(p)).unwrap();
    }
    for f in ["a/b/f1.txt", "a/b/f2.txt", "a/b/f3.txt", "a/b/f4.txt", "a/b/f5.txt", "a/c/g.txt"] {
        fs::write(d.join(f), "x").unwrap();
    }
    let text = |h| -> Vec<String> {
        rendered(Source::Path(&d), &Options { width: None, height: h, git: false, focus: None })
            .unwrap()
            .iter()
            .map(flat)
            .collect()
    };
    let all = text(Some(40));
    assert!(
        all.iter().any(|l| l.contains("f3.txt")) && all.iter().any(|l| l.contains("g.txt")),
        "{all:?}"
    );
    // Short: two per folder at every level, and it fits.
    let few = text(Some(8));
    assert!(few.len() <= 8, "{few:?}");
    assert!(
        few.iter().any(|l| l.contains("f1.txt")) && !few.iter().any(|l| l.contains("f3.txt")),
        "{few:?}"
    );
    assert!(few.iter().any(|l| l.contains("more")), "{few:?}");
    // Very short: the rows are cut to the room.
    let tiny = text(Some(2));
    assert!(tiny.len() <= 2, "{tiny:?}");
}

#[test]
fn single_folder_chains_merge_and_empty_folders_collapse() {
    let d = tmp("empties");
    fs::create_dir_all(d.join("one/two/three")).unwrap();
    fs::write(d.join("one/two/three/f.txt"), "x").unwrap();
    fs::create_dir(d.join("solo")).unwrap(); // one empty folder
    for n in ["e1", "e2", "e3"] {
        fs::create_dir_all(d.join("pile").join(n)).unwrap();
    }
    fs::write(d.join("file.txt"), "x").unwrap();
    let text: Vec<String> =
        rendered(Source::Path(&d), &Options { width: None, height: None, git: false, focus: None })
            .unwrap()
            .iter()
            .map(flat)
            .collect();
    // `one/two/three` is one row with its file under it.
    assert!(text.iter().any(|l| l.contains("one/two/three")), "{text:?}");
    // `pile` only holds empty folders: its listing is one line (and it merges into nothing).
    assert!(text.iter().any(|l| l.contains("· 3 empty folders")), "{text:?}");
    // One empty folder is shown by name, marked, after the files.
    let solo = text.iter().position(|l| l.contains("solo") && l.contains("(empty)")).expect("solo");
    let file = text.iter().position(|l| l.contains("file.txt")).unwrap();
    assert!(solo > file, "empty folders go last: {text:?}");
    // Folders with content come first.
    assert!(text[0].contains("one/two/three"), "{text:?}");
}

#[test]
fn a_huge_folder_is_cut_and_says_so() {
    let d = tmp("huge");
    for i in 0..260 {
        fs::write(d.join(format!("f{i:03}")), "x").unwrap();
    }
    let text: Vec<String> =
        rendered(Source::Path(&d), &Options { width: None, height: None, git: false, focus: None })
            .unwrap()
            .iter()
            .map(flat)
            .collect();
    assert_eq!(text.len(), 201, "{}", text.len());
    assert!(text.last().unwrap().contains("more not shown"), "{:?}", text.last());
}

/// A temp repository on `main` with one commit holding `a.txt` and `sub/s.txt`.
fn git_repo(name: &str) -> std::path::PathBuf {
    let d = tmp(name);
    let run = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&d)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .status()
            .unwrap()
            .success();
        assert!(ok);
    };
    run(&["init", "-q", "-b", "main"]);
    fs::write(d.join("a.txt"), "1\n2\n3\n").unwrap();
    fs::create_dir(d.join("sub")).unwrap();
    fs::write(d.join("sub/s.txt"), "s\n").unwrap();
    run(&["add", "."]);
    run(&["commit", "-q", "-m", "i"]);
    d.canonicalize().unwrap()
}

/// The text of a line, with the styles dropped.
fn flat(l: &Line) -> String {
    l.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn text_marks_changed_rows_and_no_git_disables() {
    let d = git_repo("gtext");
    fs::write(d.join("a.txt"), "1\nX\n3\n").unwrap();
    let on = rendered(
        Source::Path(&d.join("a.txt")),
        &Options { width: Some(20), height: None, git: true, focus: None },
    )
    .unwrap();
    assert!(flat(&on[1]).starts_with('▎'));
    assert!(on[1].spans.iter().skip(1).all(|s| s.style.bg.is_some()), "row tinted");
    assert!(flat(&on[0]).starts_with(' ') && on[0].spans.iter().all(|s| s.style.bg.is_none()));
    let off = rendered(
        Source::Path(&d.join("a.txt")),
        &Options { width: Some(20), height: None, git: false, focus: None },
    )
    .unwrap();
    assert!(!flat(&off[1]).contains('▎') && off[1].spans.iter().all(|s| s.style.bg.is_none()));
}

#[test]
fn dir_shows_dot_files_but_not_ignored_ones_and_a_long_name_shrinks() {
    let d = tmp("dotignored");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&d)
            .status()
            .unwrap()
            .success()
    );
    fs::write(d.join(".gitignore"), "build\n").unwrap();
    fs::create_dir(d.join("build")).unwrap();
    fs::write(d.join("build/out.o"), "x").unwrap();
    fs::write(d.join(".env"), "x").unwrap();
    let long = format!("{}.txt", "n".repeat(60));
    fs::write(d.join(&long), "x").unwrap();
    let opts = Options { width: Some(50), height: None, git: false, focus: None };
    let text: Vec<String> = rendered(Source::Path(&d), &opts).unwrap().iter().map(flat).collect();
    let all = text.join("\n");
    assert!(all.contains(".env") && all.contains(".gitignore"), "dot files show: {all}");
    assert!(
        !all.contains("build") && !all.contains(".git\n") && !all.contains("out.o"),
        "ignored and .git stay out: {all}"
    );
    let row = text
        .iter()
        .find(|l| l.contains('…'))
        .unwrap_or_else(|| panic!("the long name is cut: {all}"));
    let width = |l: &String| unicode_width::UnicodeWidthStr::width(l.as_str());
    let short = text.iter().find(|l| l.contains(".env")).unwrap();
    assert_eq!(width(row), width(short), "the right column keeps its place: {row:?} {short:?}");
}

#[test]
fn dir_shows_git_signs() {
    let d = git_repo("gdir");
    fs::write(d.join("a.txt"), "changed\n").unwrap();
    fs::write(d.join("sub/new.txt"), "n\n").unwrap();
    let on = rendered(
        Source::Path(&d),
        &Options { width: Some(80), height: None, git: true, focus: None },
    )
    .unwrap();
    let text: Vec<String> = on.iter().map(flat).collect();
    assert!(text.iter().any(|l| l.contains("sub") && l.trim_end().ends_with('?')), "{text:?}");
    assert!(text.iter().any(|l| l.contains("a.txt") && l.trim_end().ends_with('M')), "{text:?}");
    let off = rendered(
        Source::Path(&d),
        &Options { width: Some(80), height: None, git: false, focus: None },
    )
    .unwrap();
    assert!(off.iter().map(flat).all(|l| !l.trim_end().ends_with('M')));
}

#[test]
fn focus_centers_window_and_highlights_row() {
    let d = tmp("focus");
    let f = d.join("big.txt");
    let body: String = (1..=100).map(|n| format!("line {n}\n")).collect();
    fs::write(&f, body).unwrap();
    let o = Options { width: Some(20), height: Some(10), git: false, focus: Some(50) };
    let lines = rendered(Source::Path(&f), &o).unwrap();
    assert_eq!(lines.len(), 10);
    let text: Vec<String> = lines.iter().map(flat).collect();
    assert!(text.iter().any(|l| l.contains("line 50")), "{text:?}");
    assert!(text[0].contains("line 45") || text[0].contains("line 46"), "{text:?}");
    let hit = lines.iter().position(|l| flat(l).contains("line 50")).unwrap();
    assert!(lines[hit].spans.iter().all(|s| s.style.bg.is_some()));
    assert_eq!(lines.iter().filter(|l| l.spans.iter().any(|s| s.style.bg.is_some())).count(), 1);
    // Near the end the window is clamped, not padded.
    let o = Options { focus: Some(100), ..o };
    let text: Vec<String> = rendered(Source::Path(&f), &o).unwrap().iter().map(flat).collect();
    assert!(text.last().unwrap().contains("line 100"), "{text:?}");
    assert_eq!(text.len(), 10);
}
#[test]
fn commit_preview_has_header_message_and_files() {
    let d = git_repo("commit");
    let lines = rendered(
        Source::Commit { root: &d, rev: "HEAD" },
        &Options { width: Some(60), ..Options::default() },
    )
    .unwrap();
    let text: Vec<String> = lines.iter().map(flat).collect();
    // The subject first, then author, age and hash on one line.
    assert_eq!(text[0].trim(), "i", "{text:?}");
    assert!(text.iter().any(|l| l.contains("·") && l.contains("now")), "{text:?}");
    assert!(text.iter().any(|l| l.trim() == "i"), "{text:?}");
    assert!(
        text.iter().any(|l| l.contains("2 files") && l.contains("+4") && l.contains("−0")),
        "{text:?}"
    );
    assert!(
        text.iter().any(|l| l.contains(" A a.txt") && l.contains("+3") && l.contains("████")),
        "{text:?}"
    );
    assert!(text.iter().any(|l| l.contains("sub/s.txt")), "{text:?}");
    assert!(
        rendered(Source::Commit { root: &d, rev: "nonexistent-ref" }, &Options::default()).is_err()
    );
}

#[test]
fn commit_preview_shows_the_patch() {
    let d = git_repo("patch");
    let o = Options { width: Some(50), ..Options::default() };
    let lines = rendered(Source::Commit { root: &d, rev: "HEAD" }, &o).unwrap();
    let text: Vec<String> = lines.iter().map(flat).collect();
    let at = |s: &str| {
        text.iter().position(|l| l.contains(s)).unwrap_or_else(|| panic!("{s} in {text:?}"))
    };
    assert!(at("⋯ line 1") > at("2 files"));
    let row = at("+ 1");
    assert!(lines[row].spans.iter().all(|s| s.style.bg.is_some()), "added rows are tinted");
    assert!(flat(&lines[row]).len() >= 49, "padded to the pane width");
    // A height clamps the whole preview, patch included.
    let short =
        rendered(Source::Commit { root: &d, rev: "HEAD" }, &Options { height: Some(12), ..o })
            .unwrap();
    assert_eq!(short.len(), 12);
}

#[test]
fn preview_text_renders_given_text_not_the_file() {
    let d = git_repo("memtext");
    // The file on disk says "1 2 3"; the buffer in memory differs.
    let lines = rendered(
        Source::Text { name: &d.join("a.txt"), bytes: b"one\nedited line\nthree\n" },
        &Options { width: Some(30), focus: Some(2), ..Options::default() },
    )
    .unwrap();
    let text: Vec<String> = lines.iter().map(flat).collect();
    assert!(text.iter().any(|l| l.contains("edited line")), "{text:?}");
    assert!(!text.iter().any(|l| l.trim_end().ends_with(" 1") && l.contains(" 1 1")));
    // The focus row is highlighted; no git marks even though the file differs from HEAD.
    assert!(
        lines[1].spans.iter().all(|s| s.style.bg.is_some())
            && lines[0].spans.iter().all(|s| s.style.bg.is_none())
    );
    assert!(!flat(&lines[1]).contains('▎'));
    assert!(matches!(
        rendered(Source::Text { name: Path::new("x"), bytes: &[0, 1, 2] }, &Options::default()),
        Err(Error::Unsupported(_))
    ));
}

#[test]
fn file_diff_preview_shows_the_chosen_side() {
    let d = git_repo("filediff");
    fs::write(d.join("a.txt"), "1\nSTAGED\n3\n").unwrap();
    let run = |args: &[&str]| {
        assert!(
            std::process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .current_dir(&d)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .status()
                .unwrap()
                .success()
        );
    };
    run(&["add", "a.txt"]);
    fs::write(d.join("a.txt"), "1\nSTAGED\n3\nUNSTAGED\n").unwrap();
    let o = Options { width: Some(40), ..Options::default() };
    let text = |side| -> Vec<String> {
        rendered(Source::FileDiff { root: &d, path: Path::new("a.txt"), side }, &o)
            .unwrap()
            .iter()
            .map(flat)
            .collect()
    };

    let staged = text(git_core::Side::Staged);
    assert!(staged[0].contains("a.txt"), "no blank first line: {staged:?}");
    assert!(
        staged.iter().any(|l| l.contains("STAGED"))
            && !staged.iter().any(|l| l.contains("UNSTAGED")),
        "{staged:?}"
    );
    let unstaged = text(git_core::Side::Unstaged);
    assert!(
        unstaged.iter().any(|l| l.contains("+ UNSTAGED"))
            && !unstaged.iter().any(|l| l.contains("- ")),
        "{unstaged:?}"
    );
    // A file with no change on that side says so.
    let none = rendered(
        Source::FileDiff { root: &d, path: Path::new("sub/s.txt"), side: git_core::Side::Staged },
        &o,
    )
    .unwrap();
    assert!(flat(none.last().unwrap()).contains("no changes"));
}

#[test]
fn ansi_resets_after_styled_span() {
    let lines = vec![Line::from(ratatui::text::Span::styled(
        "x",
        ratatui::style::Style::new().fg(ratatui::style::Color::Rgb(1, 2, 3)),
    ))];
    assert_eq!(ansi::to_ansi(&lines), "\x1b[38;2;1;2;3mx\x1b[0m\n");
}

#[test]
fn markdown_is_highlighted_and_flake_lock_is_json() {
    let d = tmp("md");
    let md = d.join("r.md");
    fs::write(&md, "# Title\n\nsome **bold** and `code` text\n\n- item\n").unwrap();
    let lines = rendered(
        Source::Path(&md),
        &Options { width: None, height: None, git: false, focus: Some(1) },
    )
    .unwrap();
    // More than one color among the spans of the file: it is highlighted, not plain.
    let colors: std::collections::HashSet<_> =
        lines.iter().flat_map(|l| l.spans.iter()).filter_map(|s| s.style.fg).collect();
    assert!(colors.len() >= 3, "{colors:?}");
    // A heading is bold.
    assert!(
        lines[0].spans.iter().any(|s| s.content.contains("Title")
            && s.style.add_modifier.contains(ratatui::style::Modifier::BOLD)),
        "{:?}",
        lines[0]
    );

    let lock = d.join("flake.lock");
    fs::write(&lock, "{\n  \"nodes\": { \"root\": { \"inputs\": {} } },\n  \"version\": 7\n}\n")
        .unwrap();
    let lines = rendered(
        Source::Path(&lock),
        &Options { width: None, height: None, git: false, focus: None },
    )
    .unwrap();
    let colors: std::collections::HashSet<_> =
        lines.iter().flat_map(|l| l.spans.iter()).filter_map(|s| s.style.fg).collect();
    assert!(colors.len() >= 3, "flake.lock should be highlighted as JSON: {colors:?}");
    let plain = d.join("x.lock");
    fs::write(&plain, "{\n  \"nodes\": 1\n}\n").unwrap();
    let lines = rendered(
        Source::Path(&plain),
        &Options { width: None, height: None, git: false, focus: None },
    )
    .unwrap();
    let plain_colors: std::collections::HashSet<_> =
        lines.iter().flat_map(|l| l.spans.iter()).filter_map(|s| s.style.fg).collect();
    assert!(plain_colors.len() < colors.len(), "other .lock files stay plain");
}

#[test]
fn list_is_flat_shows_dot_and_ignored_files_with_sizes() {
    let d = tmp("list");
    fs::write(d.join(".gitignore"), "build\n").unwrap();
    fs::create_dir(d.join("build")).unwrap();
    fs::create_dir(d.join("src")).unwrap();
    fs::write(d.join("src/inner.rs"), "x").unwrap();
    fs::write(d.join(".env"), vec![b'x'; 2048]).unwrap();
    let opts = Options { width: Some(80), height: None, git: false, focus: None };
    let rows: Vec<String> =
        rendered(Source::Listing(&d), &opts).unwrap().iter().map(flat).collect();
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(rows[0].contains("build") && rows[1].contains("src"), "folders first: {rows:?}");
    assert!(rows[2].contains(".env") && rows[2].contains("2.0 K"), "{rows:?}");
    assert!(!rows.iter().any(|r| r.contains("inner.rs")), "not a tree: {rows:?}");
}

#[test]
fn raw_tables_show_a_csv_as_text_instead_of_a_grid() {
    let d = tmp("rawcsv");
    let f = d.join("t.csv");
    fs::write(&f, "a,b\n1,2\n").unwrap();
    let opts = Options::default();
    let theme = Theme::default();
    let cx = ui::Context::new(&theme);
    let show = |view: &View| -> Vec<String> {
        preview(Source::Path(&f), &cx, &opts, view).unwrap().lines.iter().map(flat).collect()
    };

    let grid = show(&View::default());
    assert!(grid.iter().any(|l| l.starts_with('╭')), "{grid:?}");

    let text = show(&View { raw_tables: true, ..View::default() });
    assert!(!text.iter().any(|l| l.contains('╭')) && text.iter().any(|l| l.contains("a,b")));
}

#[test]
fn a_patch_source_tells_where_its_files_start() {
    let theme = Theme::default();
    let cx = ui::Context::new(&theme);
    let opts = Options { width: Some(80), ..Options::default() };
    let patch = "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n";
    let made = preview(Source::Patch(patch), &cx, &opts, &View::default()).unwrap();
    assert!(!made.lines.is_empty());
    assert_eq!(made.anchors.paths, vec!["x".to_string()]);
}
