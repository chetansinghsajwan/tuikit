//! Syntax-highlighted text with a line-number gutter.

mod indent;
mod marks;

use crate::git::{self, LineKind};
use crate::syntax::{TAB, style_of, syntax_of, syntax_set, syntax_theme};
use crate::{Error, Options};
use indent::indent_depths;
use marks::line_marks;
use ratatui::style::Color;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use std::io::Read;
use std::path::Path;
use syntect::easy::HighlightLines;
use unicode_width::UnicodeWidthStr;

/// Cap on bytes read, so a huge file never stalls a preview.
const MAX_BYTES: u64 = 1 << 20;

/// Whether the bytes look like a binary file (a NUL byte in the first 8000).
fn is_binary(buf: &[u8]) -> bool {
    buf.iter().take(8000).any(|&b| b == 0)
}

/// Preview of the text file at `path`, highlighted, with a line-number gutter and git marks.
pub(crate) fn render(
    path: &Path,
    cx: &ui::Context,
    opts: &Options,
) -> Result<Vec<Line<'static>>, Error> {
    let mut buf = Vec::new();
    std::fs::File::open(path)?.take(MAX_BYTES).read_to_end(&mut buf)?;
    render_bytes(path, &buf, cx, opts, opts.git)
}

/// Render `buf` as the contents of `path` (which only picks the syntax and,
/// with `git_marks`, the file to compare against `HEAD`). Used for text that
/// is not on disk as shown, e.g. an editor buffer with unsaved changes.
pub(crate) fn render_bytes(
    path: &Path,
    buf: &[u8],
    cx: &ui::Context,
    opts: &Options,
    git_marks: bool,
) -> Result<Vec<Line<'static>>, Error> {
    let theme = cx.theme;
    let buf = &buf[..buf.len().min(MAX_BYTES as usize)];
    if is_binary(buf) {
        return Err(Error::Unsupported("binary".into()));
    }
    let text = String::from_utf8_lossy(buf);

    let syntaxes = syntax_set();
    let syntax = syntax_of(path, text.lines().next());
    let syn_theme = syntax_theme(theme);
    let mut hl = HighlightLines::new(syntax, &syn_theme);

    let limit = opts.height_or(usize::MAX);
    let total = text.lines().count();
    let digits = total.max(1).to_string().len().max(3); // room for rows up to 999
    let gutter = Style::new().fg(theme.colors.muted.into());
    let marks = if git_marks && opts.git { line_marks(path, total) } else { Vec::new() };
    let (depths, unit) = indent_depths(&text);
    // With a focus line and a height, show a window centered on it.
    let start = match (opts.focus, opts.height) {
        (Some(f), Some(_)) => {
            let centered = (f as usize).saturating_sub(1).saturating_sub(limit / 2);
            centered.min(total.saturating_sub(limit))
        }
        _ => 0,
    };

    let mut out = Vec::new();
    for (i, raw) in syntect::util::LinesWithEndings::from(&text).enumerate() {
        if i >= start.saturating_add(limit) {
            break;
        }
        // Lines before the window still feed the highlighter's state.
        let regions =
            hl.highlight_line(raw, syntaxes).map_err(|e| Error::Unsupported(e.to_string()))?;
        if i < start {
            continue;
        }
        let mark = marks.get(i).copied().flatten();
        let mut spans = Vec::new();
        if opts.git {
            // Sign column: a bar in the change color, blank otherwise.
            spans.push(match mark {
                Some((kind, ch)) => {
                    Span::styled(ch.to_string(), Style::new().fg(git::line_color(theme, kind)))
                }
                None => Span::raw(" "),
            });
        }
        spans.push(Span::styled(format!("{:>digits$} ", i + 1), gutter));
        let mut code: Vec<Span<'static>> = Vec::new();
        for (st, piece) in regions {
            let piece = piece.trim_end_matches(['\n', '\r']).replace('\t', TAB);
            if piece.is_empty() {
                continue;
            }
            let style = style_of(&st);
            code.push(Span::styled(piece, style));
        }
        // Indent guides: a thin line at each level of the line's indentation (a blank line takes its neighbors').
        let depth = depths.get(i).copied().unwrap_or(0);
        if code.is_empty() && depth > 0 {
            code.push(Span::raw(" ".repeat(depth)));
        }
        spans.extend(ui::components::tree::mark_indent(cx, code, depth, unit));
        // The focus line wins over a git tint; both span the full width.
        let row_bg = if opts.focus == Some(i as u32 + 1) {
            Some(Color::from(theme.colors.selection))
        } else if let Some((kind @ (LineKind::Added | LineKind::Modified), _)) = mark {
            Some(git::tint(theme, git::line_color(theme, kind)))
        } else {
            None
        };
        if let Some(bg) = row_bg {
            let used: usize = spans.iter().map(|s| s.content.width()).sum();
            if let Some(w) = opts.width {
                spans.push(Span::raw(" ".repeat((w as usize).saturating_sub(used))));
            }
            for s in &mut spans {
                s.style = s.style.bg(bg);
            }
        }
        out.push(Line::from(spans));
    }
    Ok(out)
}
