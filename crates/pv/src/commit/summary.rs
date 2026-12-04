//! The files a commit changed: a count line, then one row per file with its counts and a size bar.

use crate::git;
use ::git::FileChange;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

/// The most changed-file rows shown before a "more" line.
const MAX_ROWS: usize = 14;

/// The width in cells of the bar that shows how big a file change is.
const BAR: usize = 8;

/// The files of `changes`: how many and the lines added and removed, then one row each, the folder muted
/// and the name in the colour of its state, the counts in two right-aligned columns and a bar showing how
/// big the change is next to the others.
pub(super) fn files_lines(
    cx: &ui::Context,
    changes: &[FileChange],
    width: Option<usize>,
) -> Vec<Line<'static>> {
    let theme = cx.theme;
    let c = &theme.colors;
    let muted = Style::new().fg(c.muted.into());
    let fg = Style::new().fg(c.fg.into());
    let mut out: Vec<Line<'static>> = Vec::new();
    let (added, removed): (u32, u32) =
        changes.iter().fold((0, 0), |(a, r), f| (a + f.added, r + f.removed));
    out.push(Line::from(vec![
        Span::styled(
            format!("{} file{}", changes.len(), if changes.len() == 1 { "" } else { "s" }),
            fg.add_modifier(Modifier::BOLD),
        ),
        Span::styled("   ", muted),
        Span::styled(format!("+{added}"), Style::new().fg(c.git.added.into())),
        Span::raw(" "),
        Span::styled(format!("−{removed}"), Style::new().fg(c.git.deleted.into())),
    ]));
    let biggest = changes.iter().map(|f| f.added + f.removed).max().unwrap_or(1).max(1);
    let counts = ui::components::tree::CountWidths::of(
        changes.iter().map(|f| (!f.binary).then_some((f.added, f.removed))),
    );
    for f in changes.iter().take(MAX_ROWS) {
        let kind_color = git::kind_color(theme, f.kind);
        let (dir, name) = match f.path.rsplit_once('/') {
            Some((d, n)) => (format!("{d}/"), n.to_string()),
            None => (String::new(), f.path.clone()),
        };
        let counts_w = counts.width();
        let left = 3 + dir.width() + name.width();
        let tail = counts_w + 2 + BAR;
        let pad = width.map(|w| w.saturating_sub(left + tail).max(1)).unwrap_or(2);
        let mut spans = vec![
            Span::styled(format!(" {} ", f.kind.letter()), Style::new().fg(kind_color)),
            Span::styled(dir, muted),
            Span::styled(name, Style::new().fg(kind_color)),
            Span::raw(" ".repeat(pad)),
        ];
        spans.extend(ui::components::tree::line_counts(
            cx,
            (!f.binary).then_some((f.added, f.removed)),
            counts,
        ));
        spans.push(Span::raw("  "));
        // Filled cells in proportion to the biggest change of the commit, green and red by share.
        let total = f.added + f.removed;
        let filled = if total == 0 {
            0
        } else {
            ((total as usize * BAR).div_ceil(biggest as usize)).clamp(1, BAR)
        };
        let green = if total == 0 {
            0
        } else {
            ((f.added as usize * filled).div_ceil(total as usize)).min(filled)
        };
        spans.push(Span::styled("█".repeat(green), Style::new().fg(c.git.added.into())));
        spans.push(Span::styled("█".repeat(filled - green), Style::new().fg(c.git.deleted.into())));
        spans.push(Span::styled(
            "░".repeat(BAR - filled),
            Style::new().fg(ui::mix(c.muted.into(), c.bg.into(), 40)),
        ));
        out.push(Line::from(spans));
    }
    if changes.len() > MAX_ROWS {
        let rest: u32 = changes.iter().skip(MAX_ROWS).map(|f| f.added + f.removed).sum();
        out.push(Line::from(Span::styled(
            format!("   … {} more files, {rest} lines", changes.len() - MAX_ROWS),
            muted,
        )));
    }
    out
}
