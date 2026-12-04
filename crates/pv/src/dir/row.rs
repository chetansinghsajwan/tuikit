//! One entry as a row of the common file tree: its name, and on the right permissions, size, age and
//! the git sign.

use super::entry::Entry;
use crate::Options;
use crate::git::{self, Kind};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use std::time::SystemTime;

/// How long ago `t` was, or `-` when the time is unknown.
pub(super) fn relative(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return "-".into() };
    let secs = SystemTime::now().duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
    match secs {
        0..=59 => "now".into(),
        60..=3599 => format!("{}m ago", secs / 60),
        3600..=86399 => format!("{}h ago", secs / 3600),
        86400..=2_591_999 => format!("{}d ago", secs / 86400),
        _ => format!("{}mo ago", secs / 2_592_000),
    }
}

/// The `rwx` permission string in three groups; the owner bits are colored, the others muted.
fn perm_spans(mode: u32, cx: &ui::Context) -> Vec<Span<'static>> {
    let theme = cx.theme;
    let c = &theme.colors;
    let mut out = Vec::new();
    for i in 0..9 {
        let bit = 8 - i;
        let set = mode & (1 << bit) != 0;
        let ch = ['r', 'w', 'x'][i % 3];
        let (text, color) = if !set {
            ('-', c.muted)
        } else if i >= 3 {
            (ch, c.muted)
        } else {
            (
                ch,
                match ch {
                    'r' => c.success,
                    'w' => c.warning,
                    _ => c.error,
                },
            )
        };
        out.push(Span::styled(text.to_string(), Style::new().fg(color.into())));
        if i == 2 || i == 5 {
            out.push(Span::raw(" "));
        }
    }
    out
}

/// What a row shows beyond the entry itself.
#[derive(Clone, Copy, Default)]
pub(super) struct Extra<'a> {
    /// A muted remark after the name.
    pub(super) note: Option<&'a str>,

    /// A size column before the age (the flat list has one, the tree does not).
    pub(super) size: bool,
}

/// One entry as the common file-tree row (`ui::components::tree::file_row`): guides, icon, git-colored name, and with a
/// width the right column (permissions, age) and the git sign. The name shrinks to leave them room.
pub(super) fn row(
    depth: usize,
    open: bool,
    e: &Entry,
    opts: &Options,
    state: Option<(char, Kind)>,
    cx: &ui::Context,
    extra: Extra,
) -> Line<'static> {
    let theme = cx.theme;
    let c = &theme.colors;
    let (mut trailing, mut signs) = (Vec::new(), Vec::new());
    if opts.width.is_some() {
        trailing = perm_spans(e.mode, cx);
        if extra.size {
            let size = if e.is_dir { "-".to_string() } else { human_size(e.size) };
            trailing.push(Span::styled(format!("  {size:>6}"), Style::new().fg(c.muted.into())));
        }
        trailing.push(Span::styled(
            format!("  {:>8}", relative(e.mtime)),
            Style::new().fg(c.muted.into()),
        ));
        if opts.git {
            trailing.push(Span::raw(" "));
            signs =
                state.map(|(ch, kind)| (ch, git::kind_color(theme, kind))).into_iter().collect();
        }
    }
    let row = ui::components::tree::FileRow {
        depth,
        name: &e.name,
        is_dir: e.is_dir,
        is_open: open,
        is_executable: e.mode & 0o111 != 0,
        tint: state.map(|(_, kind)| git::kind_color(theme, kind)),
        is_focused: true,
        note: extra.note,
        trailing,
        signs,
        ..Default::default()
    };
    ui::components::tree::file_row_line(cx, &row, opts.width)
}

/// A size in bytes as `512 B`, `3.4 K`, `12 M`, `1.2 G` (powers of 1024).
fn human_size(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 || v >= 10.0 {
        format!("{v:.0} {}", UNITS[u])
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}
