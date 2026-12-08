//! Drawing, and what drawing needs: git signs, folder counts, the footer.

use super::*;
use unicode_width::UnicodeWidthStr;

/// The most cells the owner column takes; a longer name is cut with `…`.
const OWNER_MAX_WIDTH: usize = 16;

/// The fewest cells a name keeps before the size and time columns drop, so a sidebar shows names only.
const NAME_BEFORE_COLUMNS: u16 = 20;

impl Browser {
    /// The git letter and kind to show for a row, if it has a change.
    pub(super) fn git_state(&self, row: &Row) -> Option<(char, Kind)> {
        let (repo, status) = self.git.as_ref()?;
        let rel_path = repo.relative(&row.path)?;
        if row.is_dir {
            status.dir(&rel_path).map(|k| (k.letter(), k))
        } else {
            status.get(&rel_path)?.sign()
        }
    }

    /// Every state beneath a folder, most serious first (a file has one sign, see `git_state`).
    pub(super) fn git_dir_kinds(&self, row: &Row) -> Vec<Kind> {
        let Some((repo, status)) = self.git.as_ref() else { return Vec::new() };
        match repo.relative(&row.path) {
            Some(rel_path) if row.is_dir => status.dir_kinds(&rel_path),
            _ => Vec::new(),
        }
    }

    /// Start counting the visible folders' sizes (a few at a time) while the size column is on.
    pub(super) fn count_visible_dirs(&mut self) {
        if !matches!(self.opts.columns, Columns::Full | Columns::SizeTime) {
            return;
        }
        let mut running = self.dir_sizes.values().filter(|d| !d.state().1).count();
        let visible: Vec<PathBuf> = self
            .table
            .shown()
            .iter()
            .filter_map(|&i| self.rows.get(i))
            .filter(|r| r.is_dir)
            .map(|r| r.path.clone())
            .collect();
        for p in visible {
            if running >= 3 {
                break;
            }
            if !self.dir_sizes.contains_key(&p) {
                self.dir_sizes.insert(p.clone(), meta::DirSize::spawn(p));
                running += 1;
            }
        }
    }

    /// The folder sizes of the visible rows and how far each count is.
    pub(super) fn size_signature(&self) -> Vec<(PathBuf, (u64, bool))> {
        self.table
            .shown()
            .iter()
            .filter_map(|&i| self.rows.get(i))
            .filter_map(|r| self.dir_sizes.get(&r.path).map(|d| (r.path.clone(), d.state())))
            .collect()
    }

    /// Call between events: starts more folder counts and says whether something on
    /// screen changed by itself (a count moved), so the host knows to redraw.
    pub fn tick(&mut self) -> bool {
        self.poll_job();
        self.count_visible_dirs();
        std::mem::take(&mut self.redraw)
            || self.job.is_some()
            || self.size_signature() != self.sizes_shown
    }

    /// The title of the popup for each kind of prompt.
    pub(super) fn prompt_title(kind: &PromptKind) -> &'static str {
        match kind {
            PromptKind::Create(_) => "new",
            PromptKind::Rename(_) => "rename",
            PromptKind::OpenWith(_) => "open with",
        }
    }

    /// The footer: a confirmation question, a bookmark wait, a paste or the last message. An
    /// open prompt has no footer, `render_overlay` draws it.
    pub(super) fn footer(&self, cx: &ui::Context) -> Option<Line<'static>> {
        let theme = cx.theme;
        let c = &theme.colors;
        match &self.mode {
            Mode::Prompt(..) | Mode::Choose(..) => None,
            Mode::Confirm(kind, targets) => {
                let what = if targets.len() == 1 {
                    targets[0]
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default()
                } else {
                    format!("{} items", targets.len())
                };
                let verb = if *kind == ConfirmKind::Trash { "Trash" } else { "Delete permanently" };
                Some(
                    Footer::Question(format!(
                        "{verb} {what}? ({} again, Esc cancels)",
                        kind.confirm_key()
                    ))
                    .line(cx),
                )
            }
            Mode::Bookmark(op) => {
                let verb = match op {
                    BookmarkOp::Set => "save here as",
                    BookmarkOp::Jump => "go to",
                    BookmarkOp::Delete => "remove",
                };
                let mut spans =
                    vec![Span::styled(format!("{verb}: "), Style::new().fg(c.accent.into()))];
                for (k, p) in self.bookmarks.iter() {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| p.display().to_string());
                    spans.push(Span::styled(format!("{k}"), Style::new().fg(c.warning.into())));
                    spans.push(Span::styled(format!(" {name}  "), Style::new().fg(c.muted.into())));
                }
                Some(Line::from(spans))
            }
            Mode::Normal if self.job.is_some() => self.job_line(cx),
            Mode::Normal => self.message.as_ref().map(|n| Footer::Notice(n).line(cx)),
        }
    }

    /// Draws what floats over the screen: the open prompt or the list of ways to open a file, as a popup
    /// centred in `area`. A host calls
    /// it after everything else is drawn, with the most room it has, so the popup is not cut to the
    /// browser's own pane.
    pub fn render_overlay(&self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        match &self.mode {
            Mode::Prompt(kind, input) => {
                ui::components::prompt::popup(cx, Self::prompt_title(kind), input, area, buf);
            }
            Mode::Choose(_, choose, _) => choose.render(area, buf, cx),
            Mode::Normal | Mode::Confirm(..) | Mode::Bookmark(_) => {}
        }
    }

    /// Draw the browser in `area`; `focused` colors the border like any focused pane.
    pub fn render(&mut self, area: Rect, buf: &mut Buffer, cx: &ui::Context, focused: bool) {
        let theme = cx.theme;
        self.poll_job();
        let c = &theme.colors;
        let title = self
            .root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "/".into());
        let icon = theme.icons.dir(&title, true);
        let pane = Pane::new().title(&title).icon(icon).focused(focused);
        let mut inner = pane.draw(cx, area, buf);
        if inner.height == 0 || inner.width < 4 {
            return;
        }

        if let Some(line) = self.footer(cx) {
            let y = inner.bottom() - 1;
            let footer_area = Rect { y, height: 1, ..inner };
            Paragraph::new(line).render(footer_area, buf);
            inner.height -= 1;
            if inner.height == 0 {
                return;
            }
        }

        // The list is taken out so the rows can read the browser while it scrolls. The folders above the
        // top row stay pinned at the top while scrolling (the table's tree), so the path is never lost.
        let mut list = std::mem::take(&mut self.table);
        let sizes = &self.dir_sizes;

        // Every row's owner is padded to the widest one on screen, so the column lines up.
        let owner_width =
            self.rows.iter().map(|r| r.owner.width()).max().unwrap_or(0).min(OWNER_MAX_WIDTH);
        let row = |i: usize| {
            let row = &self.rows[i];
            let git = self.git_state(row);
            let submodule = row.is_dir
                && self.git.as_ref().is_some_and(|(r, s)| {
                    r.relative(&row.path).is_some_and(|p| s.is_submodule(&p))
                });
            let tint = git.map(|(_, k)| pv::git::kind_color(theme, k));

            // Size and modified-time columns sit left of the git sign; the table drops them when the
            // pane is too narrow for the name.
            let mut trailing: Vec<Span<'static>> = Vec::new();
            let mode = self.opts.columns;
            if mode != Columns::Off {
                let muted = Style::new().fg(c.muted.into());
                if matches!(mode, Columns::Full | Columns::PermTime) {
                    trailing.extend(meta::perm_spans(cx, &meta::perm_string(row.mode), false));
                    trailing.push(Span::styled(" ", muted));
                }
                if mode == Columns::Full && owner_width > 0 {
                    let owner = ui::text::fit(&row.owner, owner_width);
                    let pad = owner_width.saturating_sub(owner.width());
                    trailing.push(Span::styled(format!("{owner}{} ", " ".repeat(pad)), muted));
                }
                let mut text = String::new();
                if matches!(mode, Columns::Full | Columns::SizeTime) {
                    let size = if row.is_dir {
                        sizes.get(&row.path).map(|d| meta::size_cell(d.state())).unwrap_or_default()
                    } else {
                        meta::size_short(row.size)
                    };
                    text.push_str(&format!("{size:>5} "));
                }
                text.push_str(&format!("{:>8}", meta::time_relative(row.modified)));
                trailing.push(Span::styled(text, muted));
            }

            // A folder with several kinds of change shows one sign for each, the most serious on the left.
            let kinds = self.git_dir_kinds(row);
            let signs: Vec<(char, Color)> = if kinds.len() > 1 {
                kinds.iter().map(|k| (k.letter(), pv::git::kind_color(theme, *k))).collect()
            } else if let Some((ch, kind)) = git {
                vec![(ch, pv::git::kind_color(theme, kind))]
            } else {
                Vec::new()
            };

            ui::components::tree::FileRow {
                depth: usize::from(row.depth),
                name: &row.name,
                is_dir: row.is_dir,
                is_open: self.expanded.contains(&row.path),
                is_executable: !row.is_dir && is_executable(&row.path),
                icon: submodule.then_some(theme.icons.submodule),
                tint,
                // Marked rows: yellow (yazi's selected color) and underlined (no column is spent on a marker).
                is_marked: self.marked.contains(&row.path),
                is_cut: self.clip.as_ref().is_some_and(|k| k.cut && k.paths.contains(&row.path)),
                is_hidden: row.name.starts_with('.'),
                is_ignored: row.ignored,
                trailing,
                signs,
                ..Default::default()
            }
            .row(cx)
        };
        let mut columns = ui::components::tree::file_columns();
        columns[0].min = NAME_BEFORE_COLUMNS;
        list.view(self.rows.len(), &columns, row)
            .pane(area)
            .focused(focused)
            .tree(|i| usize::from(self.rows[i].depth))
            .render(cx, inner, buf);
        self.table = list;
        // The rows on screen are known now; their folder sizes start counting.
        self.count_visible_dirs();
        self.sizes_shown = self.size_signature();
    }
}
