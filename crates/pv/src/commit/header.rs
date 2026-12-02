//! The top of a commit preview: the subject and message with who, when and which refs, or for a
//! range the two commits compared.

use git_core::{CommitInfo, Repo};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

/// The two commits of a range, `from` and `to`; `to_label` names the `to` side when it is not a commit
/// of its own (the work tree).
pub(super) fn range_lines(
    cx: &ui::Context,
    base: &CommitInfo,
    info: &CommitInfo,
    to_label: Option<&str>,
) -> Vec<Line<'static>> {
    let c = &cx.theme.colors;
    let muted = Style::new().fg(c.muted.into());
    let fg = Style::new().fg(c.fg.into());
    let label = |s: &str| Span::styled(format!("{s:<7}"), muted);
    let mut out = Vec::new();
    // A range: the two commits being compared, not one commit's details.
    for (name, i, label_text) in [("from", base, None), ("to", info, to_label)] {
        let spans = match label_text {
            Some(text) => {
                vec![label(name), Span::styled(text.to_string(), fg.add_modifier(Modifier::BOLD))]
            }
            None => {
                let mut s = vec![
                    label(name),
                    Span::styled(
                        format!("{} ", &i.oid[..i.oid.len().min(8)]),
                        Style::new().fg(c.warning.into()),
                    ),
                ];
                s.extend(ui::subject::spans(
                    cx,
                    i.message.lines().next().unwrap_or(""),
                    fg.add_modifier(Modifier::BOLD),
                ));
                s
            }
        };
        out.push(Line::from(spans));
    }
    out
}

/// One commit: what it is first (the subject, then the rest of the message wrapped to `width`), then who,
/// when and which refs it carries, in one line.
pub(super) fn commit_lines(
    cx: &ui::Context,
    repo: &Repo,
    info: &CommitInfo,
    width: Option<usize>,
) -> Vec<Line<'static>> {
    let c = &cx.theme.colors;
    let muted = Style::new().fg(c.muted.into());
    let fg = Style::new().fg(c.fg.into());
    let mut out: Vec<Line<'static>> = Vec::new();
    // What it is first (the subject, then the rest of the message), then who, when and where it is, in one line.
    let mut lines = info.message.lines();
    let mut subject = Vec::new();
    subject.extend(ui::subject::spans(
        cx,
        lines.next().unwrap_or(""),
        fg.add_modifier(Modifier::BOLD),
    ));
    out.push(Line::from(subject));
    let body: Vec<&str> = lines.skip_while(|l| l.trim().is_empty()).collect();
    if !body.is_empty() {
        out.push(Line::default());
        for l in body {
            for w in wrap(l, width.map(|w| w.saturating_sub(2))) {
                out.push(Line::from(Span::styled(format!("  {w}"), fg)));
            }
        }
    }
    out.push(Line::default());
    let mut meta = vec![
        Span::styled(info.author.clone(), fg),
        Span::styled("  ·  ", muted),
        Span::styled(ui::time::ago(info.time), muted),
        Span::styled("  ·  ", muted),
        Span::styled(
            info.oid[..info.oid.len().min(8)].to_string(),
            Style::new().fg(c.warning.into()),
        ),
    ];
    // Every ref on the commit, whole: the list in `gu` cuts them to fit its column.
    let names: Vec<String> = repo
        .refs()
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.oid == info.oid)
        .map(|r| r.name)
        .collect();
    if !names.is_empty() {
        meta.push(Span::styled("  ·  ", muted));
        meta.push(Span::styled(names.join(", "), Style::new().fg(c.accent.into())));
    }
    out.push(Line::from(meta));
    out
}

/// `text` broken into lines of at most `width` columns at spaces (as is when there is no width).
fn wrap(text: &str, width: Option<usize>) -> Vec<String> {
    let Some(width) = width.filter(|w| *w > 8) else { return vec![text.to_string()] };
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.width() + 1 + word.width() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    lines.push(line);
    lines
}
