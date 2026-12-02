//! The preview of the highlighted entry.

use super::super::*;

impl App {
    /// Draw the diff or summary of the highlighted entry, rebuilding it only when the entry or the
    /// width changes.
    pub(in crate::app) fn render_preview(
        &mut self,
        which: Focus,
        area: Rect,
        buf: &mut Buffer,
        cx: &ui::Context,
    ) {
        let theme = cx.theme;
        let rev = self.current_rev(which);
        let short = |s: &str| s.chars().take(8).collect::<String>();
        let whole = rev.clone().unwrap_or_default();
        let title = if let Some(p) = whole.strip_prefix('\u{4}') {
            p.to_string()
        } else if let Some(a) = whole.strip_suffix('\u{3}') {
            format!("{}..work tree", short(a))
        } else if let Some((a, b)) = whole.split_once('\u{2}') {
            format!("{}..{}", short(a), short(b))
        } else if let Some((_, p)) = whole.split_once('\u{1}') {
            if p.is_empty() { "all files".to_string() } else { p.to_string() }
        } else {
            whole
        };
        let icon = match which {
            Focus::Branches => theme.icons.branch,
            Focus::Stashes => theme.icons.stash,
            Focus::Submodules => theme.icons.git,
            _ => theme.icons.commit,
        };
        let pane = Pane::new().title(&title).icon(icon);
        let inner = pane.draw(cx, area, buf);
        let Some(rev) = rev else {
            self.preview = None;
            return;
        };
        if inner.width == 0 || inner.height == 0 {
            return;
        }
        let key = (which, rev.clone(), inner.width);
        if self.preview.as_ref().map(|p| &p.key) != Some(&key) {
            // A different commit starts with the files folded the way they fold by themselves.
            let same_rev = self.folded_commit.as_deref() == Some(rev.as_str());
            if !same_rev {
                self.preview_view.folds.clear();
                self.folded_commit = Some(rev.clone());
            }
            let opts =
                pv::Options { width: Some(inner.width), height: None, git: false, focus: None };
            let result = match rev.split_once('\u{1}') {
                _ if rev.starts_with('\u{4}') => {
                    let text = Repo::discover(&self.root)
                        .ok_or_else(|| "not a repository".to_string())
                        .and_then(|r| {
                            let path = rev.trim_start_matches('\u{4}');
                            let info = r.submodules().map_err(|e| e.to_string())?;
                            let info = info.iter().find(|s| s.path == path);
                            let mut out = String::new();
                            if let Some(s) = info {
                                out.push_str(&format!(
                                    "url     {}\ncommit  {}\nstate   {:?}{}\n\n",
                                    s.url,
                                    s.oid,
                                    s.state,
                                    if s.dirty { ", uncommitted changes inside" } else { "" }
                                ));
                            }
                            out.push_str(&r.submodule_summary(path).map_err(|e| e.to_string())?);
                            Ok(out)
                        })
                        .unwrap_or_else(|e| e);
                    let fg = Style::new().fg(theme.colors.muted.into());
                    Ok(pv::Preview {
                        lines: text
                            .lines()
                            .map(|l| Line::from(Span::styled(l.to_string(), fg)))
                            .collect(),
                        anchors: Default::default(),
                    })
                }
                _ if rev.ends_with('\u{3}') => {
                    let base = rev.trim_end_matches('\u{3}');
                    match Repo::discover(&self.root)
                        .ok_or_else(|| "not a repository".to_string())
                        .and_then(|r| r.worktree_snapshot().map_err(|e| e.to_string()))
                    {
                        Ok(snap) => pv::preview(
                            pv::Source::Range {
                                root: &self.root,
                                base: Some(base),
                                rev: &snap,
                                to_label: Some("work tree"),
                            },
                            cx,
                            &opts,
                            &self.preview_view,
                        ),
                        Err(e) => Err(pv::Error::Unsupported(e)),
                    }
                }
                _ if rev.contains('\u{2}') => {
                    let (base, oid) = rev.split_once('\u{2}').unwrap_or_default();
                    let source = pv::Source::Range {
                        root: &self.root,
                        base: Some(base),
                        rev: oid,
                        to_label: None,
                    };
                    pv::preview(source, cx, &opts, &self.preview_view)
                }
                Some((oid, prefix)) => {
                    let source = pv::Source::CommitFiles { root: &self.root, rev: oid, prefix };
                    pv::preview(source, cx, &opts, &self.preview_view)
                }
                None => {
                    let source = pv::Source::Commit { root: &self.root, rev: &rev };
                    pv::preview(source, cx, &opts, &self.preview_view)
                }
            };
            let (lines, anchors) = match result {
                Ok(made) => (made.lines, made.anchors),
                Err(e) => (
                    vec![Line::from(Span::styled(
                        e.to_string(),
                        Style::new().fg(theme.colors.muted.into()),
                    ))],
                    Default::default(),
                ),
            };
            self.preview = Some(Preview { key, lines, anchors });
            if !same_rev {
                self.preview_scroll.reset();
            }
        }
        if let Some(p) = &self.preview {
            self.preview_scroll.view(inner, p.lines.len());
            Paragraph::new(self.preview_scroll.window(&p.lines).to_vec()).render(inner, buf);
        }
    }
}
