//! Drawing: the change list, the diff pane and the compact dock view.

use super::*;

impl Panel {
    /// Only the file list (no diff pane), for a narrow dock; `focused` colors
    /// the border like any focused pane.
    pub fn render_compact(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        cx: &ui::Context,
        focused: bool,
    ) {
        self.render_list(area, buf, cx, focused);
    }

    /// Only the diff of the highlighted file, for a host that lays the panes out itself.
    pub fn render_preview_pane(&mut self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        self.render_preview(area, buf, cx);
    }

    /// Replace the list pane's title (`git: <branch>` by default).
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = Some(title.into());
    }

    /// The checked-out branch, as of the last refresh.
    pub fn branch(&self) -> &str {
        &self.branch
    }

    /// Draws the whole panel: the change list on one side and the diff on the other.
    pub fn render(&mut self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        let [list_area, preview_area] = layout::main_preview(cx, area);
        self.render_list(list_area, buf, cx, true);
        self.render_preview(preview_area, buf, cx);
    }

    /// Draws the change list pane with its footer (prompt or message).
    pub(super) fn render_list(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        cx: &ui::Context,
        focused: bool,
    ) {
        let theme = cx.theme;
        let c = &theme.colors;
        let title = self.title.clone().unwrap_or_else(|| format!("git: {}", self.branch));
        let pane = Pane::new().title(&title).icon(theme.icons.git).focused(focused);
        let mut inner = pane.draw(cx, area, buf);
        if inner.height == 0 || inner.width < 6 {
            return;
        }
        let footer = self.footer(cx);
        if !footer.is_empty() {
            let rows = (footer.len() as u16).min(inner.height);
            let top = inner.bottom() - rows;
            for (i, line) in footer
                .into_iter()
                .rev()
                .take(usize::from(rows))
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .enumerate()
            {
                Paragraph::new(line).render(Rect { y: top + i as u16, height: 1, ..inner }, buf);
            }
            if let Mode::Commit(input) = &self.mode {
                // The prompt is the last footer row.
                let (x, y) = (inner.x + 8 + input.visual_cursor() as u16, inner.bottom() - 1);
                if x < inner.right()
                    && let Some(cell) = buf.cell_mut((x, y))
                {
                    cell.set_style(Style::new().add_modifier(Modifier::REVERSED));
                }
            }
            inner.height -= rows;
            if inner.height == 0 {
                return;
            }
        }
        let (rows, tree) = (&self.rows, self.tree);
        let row = |i: usize| {
            match &rows[i] {
                Row::Folder { label, depth, count, folded, .. } => ui::components::tree::FileRow {
                    depth: *depth,
                    name: label,
                    is_dir: true,
                    is_open: !*folded,
                    count: Some(*count),
                    ..Default::default()
                }
                .row(cx),
                Row::File { change, depth } => {
                    let name = if tree {
                        change
                            .rel_path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    } else {
                        change.rel_path.display().to_string()
                    };
                    // Two marks like `git status -s`: what is staged (always in the staged color, green, so a staged file
                    // is told apart at a glance), then what is not (in the color of its change).
                    let staged = |kind: Option<Kind>| {
                        kind.map_or((' ', c.fg.into()), |k| (kind_char(k), c.success.into()))
                    };
                    let unstaged = |kind: Option<Kind>| {
                        kind.map_or((' ', c.fg.into()), |k| {
                            (kind_char(k), pv::git::kind_color(theme, k))
                        })
                    };
                    ui::components::tree::FileRow {
                        depth: *depth,
                        name: &name,
                        tint: Some(pv::git::kind_color(theme, change.kind())),
                        icon: change.submodule.then_some(theme.icons.submodule),
                        signs: vec![staged(change.staged), unstaged(change.unstaged)],
                        ..Default::default()
                    }
                    .row(cx)
                }
            }
        };
        let columns = ui::components::tree::file_columns();
        self.list
            .view(rows.len(), &columns, row)
            .tree(|i| match &rows[i] {
                Row::Folder { depth, .. } | Row::File { depth, .. } => *depth,
            })
            .pane(area)
            .focused(true)
            .empty("clean: nothing to commit")
            .render(cx, inner, buf);
    }

    /// The preview of a submodule: where it is, then the commits that moved it.
    fn submodule_lines(&self, rel_path: &Path, cx: &ui::Context) -> Vec<Line<'static>> {
        let theme = cx.theme;
        let path = rel_path.to_string_lossy();
        let mut text = String::new();
        match self.repo.submodules() {
            Ok(submodules) => {
                if let Some(s) = submodules.iter().find(|s| s.path == path) {
                    text.push_str(&format!(
                        "url     {}\ncommit  {}\nstate   {:?}{}\n\n",
                        s.url,
                        s.oid,
                        s.state,
                        if s.dirty { ", uncommitted changes inside" } else { "" }
                    ));
                }
            }
            Err(e) => {
                // Drawing has no message line: the preview itself says what is missing.
                log::warn!("cannot read the submodules: {e}");
                text.push_str(&format!("cannot read the submodules: {e}\n\n"));
            }
        }
        match self.repo.submodule_summary(&path) {
            Ok(s) => text.push_str(&s),
            Err(e) => text.push_str(&e.to_string()),
        }
        let style = Style::new().fg(theme.colors.muted.into());
        text.lines().map(|l| Line::from(Span::styled(l.to_string(), style))).collect()
    }

    /// Draws the diff of the highlighted file, reusing the cached one while nothing changed.
    pub(super) fn render_preview(&mut self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        let theme = cx.theme;

        let current =
            self.current().map(|c| (c.unstaged.is_none(), c.rel_path.clone(), c.submodule));
        let title = current.as_ref().map(|(_, p, _)| p.display().to_string()).unwrap_or_default();
        let name = title.trim_end_matches('/').rsplit('/').next().unwrap_or(&title).to_string();
        let pane = Pane::new().title(&title).icon(theme.icons.file(&name, false));
        let inner = pane.draw(cx, area, buf);

        let Some((staged, rel_path, submodule)) = current else {
            self.preview = None;
            return;
        };
        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let key = (rel_path.clone(), staged, inner.width, inner.height, self.version);
        if self.preview.as_ref().map(|p| &p.key) != Some(&key) {
            let opts =
                pv::Options { width: Some(inner.width), height: None, git: false, focus: None };
            let side = if staged { Side::Staged } else { Side::Unstaged };
            let (lines, hunks) = if submodule {
                (self.submodule_lines(&rel_path, cx), Vec::new())
            } else {
                let source = pv::Source::FileDiff { root: &self.root, path: &rel_path, side };
                match pv::preview(source, cx, &opts, &pv::View::default()) {
                    Ok(made) => (made.lines, made.anchors.hunks),
                    Err(e) => (
                        vec![Line::from(Span::styled(
                            e.to_string(),
                            Style::new().fg(theme.colors.muted.into()),
                        ))],
                        Vec::new(),
                    ),
                }
            };
            self.preview = Some(Preview { key, lines, hunks });
            self.scroll.reset();
        }

        if let Some(p) = &self.preview {
            self.scroll.view(inner, p.lines.len());
            Paragraph::new(self.scroll.window(&p.lines).to_vec()).render(inner, buf);
        }
    }
}
