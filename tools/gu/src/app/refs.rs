//! The Refs tab's tree of branches, remotes, tags and stashes.

use super::*;

impl App {
    /// What identifies row `i` of the Refs tree across reloads: the key of a section or folder, the kind and name of a ref.
    pub(super) fn ref_row_id(&self, i: usize) -> Option<String> {
        match self.ref_rows.get(i)? {
            RefRow::Section { key, .. } | RefRow::Folder { key, .. } => Some(key.clone()),
            RefRow::Item { index, .. } => {
                self.branches.get(*index).map(|r| format!("{:?}:{}", r.kind, r.name))
            }
        }
    }

    /// What the new branch prompt starts with: the folder of the branch or folder under the cursor
    /// (`feature/` on `feature/login`), so a branch made next to it is named alongside it. A remote
    /// branch gives its folder without the remote's name; tags, sections and the top level give nothing.
    pub(super) fn new_branch_prefix(&self) -> String {
        let (kind, path) = match self.ref_rows.get(self.lists[0].cursor()) {
            Some(RefRow::Item { index, .. }) => {
                let Some(r) = self.branches.get(*index) else { return String::new() };
                let folder = r.name.rsplit_once('/').map(|(f, _)| f).unwrap_or("");
                (r.kind, folder.to_string())
            }
            Some(RefRow::Folder { key, .. }) => {
                let (section, path) = key.split_once('/').unwrap_or(("", key));
                let kind = match section {
                    "b" => RefKind::Branch,
                    "r" => RefKind::Remote,
                    _ => RefKind::Tag,
                };
                (kind, path.to_string())
            }
            _ => return String::new(),
        };

        let folder = match kind {
            RefKind::Branch => path,
            RefKind::Remote => path.split_once('/').map(|(_, f)| f.to_string()).unwrap_or_default(),
            RefKind::Tag => String::new(),
        };
        if folder.is_empty() { folder } else { format!("{folder}/") }
    }

    /// The ref under the cursor of the Refs pane (`None` on a section or a folder).
    pub(super) fn current_ref(&self) -> Option<&RefInfo> {
        match self.ref_rows.get(self.lists[0].cursor())? {
            RefRow::Item { index, .. } => self.branches.get(*index),
            _ => None,
        }
    }

    /// Lay the refs out as a tree: Branches, Remotes and Tags, each with its names split at `/` into folders
    /// (`feature/login` under `feature`, `origin/main` under `origin`). Folded sections and folders hide what is in them.
    pub(super) fn build_ref_rows(&mut self, keep: Option<String>) {
        let mut rows = Vec::new();
        for (kind, label, tag) in [
            (RefKind::Branch, "Branches", "b"),
            (RefKind::Remote, "Remotes", "r"),
            (RefKind::Tag, "Tags", "t"),
        ] {
            let mut items: Vec<(usize, &RefInfo)> =
                self.branches.iter().enumerate().filter(|(_, r)| r.kind == kind).collect();
            if items.is_empty() {
                continue;
            }
            // Plain name order: the same folder stays together, `Feature/` and `feature/` are two folders.
            items.sort_by(|a, b| a.1.name.cmp(&b.1.name));
            let section = tag.to_string();
            rows.push(RefRow::Section { key: section.clone(), label, count: items.len() });
            if self.folded.contains(&section) {
                continue;
            }
            // The folders open above the previous ref, to emit only the ones that changed.
            let mut open: Vec<String> = Vec::new();
            let mut hidden_under: Option<usize> = None;
            for (index, r) in items {
                let parts: Vec<&str> = r.name.split('/').collect();
                let (folders, leaf) = parts.split_at(parts.len() - 1);
                let common =
                    open.iter().zip(folders.iter()).take_while(|(a, b)| a.as_str() == **b).count();
                open.truncate(common);
                if hidden_under.is_some_and(|d| d > common) {
                    hidden_under = None;
                }
                for (d, name) in folders.iter().enumerate().skip(common) {
                    open.push((*name).to_string());
                    if hidden_under.is_some() {
                        continue;
                    }
                    let key = format!("{section}/{}", open.join("/"));
                    let count = self
                        .branches
                        .iter()
                        .filter(|b| {
                            b.kind == kind && b.name.starts_with(&format!("{}/", open.join("/")))
                        })
                        .count();
                    rows.push(RefRow::Folder {
                        key: key.clone(),
                        name: (*name).to_string(),
                        depth: d + 1,
                        count,
                    });
                    if self.folded.contains(&key) {
                        hidden_under = Some(d + 1);
                    }
                }
                if hidden_under.is_none() {
                    rows.push(RefRow::Item {
                        index,
                        name: leaf[0].to_string(),
                        depth: folders.len() + 1,
                    });
                }
            }
        }
        // The cursor stays on the same row when it is still there.
        self.ref_rows = rows;
        let at = keep
            .and_then(|k| {
                (0..self.ref_rows.len())
                    .find(|&i| self.ref_row_id(i).as_deref() == Some(k.as_str()))
            })
            .unwrap_or(self.lists[0].cursor());
        self.lists[0].set_len(self.ref_rows.len());
        self.lists[0].set_cursor(at);
    }

    /// Scroll the diff to the next or previous hunk (or file).
    /// Open the file tree of the commit under the cursor.
    pub(super) fn open_commit_files(&mut self) {
        let Some(k) = self.commits.get(self.lists[1].cursor()).cloned() else { return };
        match self.repo.changes(&k.oid) {
            Ok(changes) => {
                self.commit_files = Some(CommitFiles::new(k.oid, k.short, k.subject, changes));
                self.detail = true;
                self.preview = None;
                self.preview_scroll.reset();
            }
            Err(e) => self.show_message(e.to_string(), true),
        }
    }

    /// Whether the files of a commit show (the Commits tab, `l` on a commit).
    pub(super) fn shows_commit_files(&self) -> bool {
        self.tab == Tab::Commits && self.commit_files.is_some()
    }

    /// The commands of the files of a commit: the tree folds, `back` goes back to the commits. The
    /// movement is the shared one (the tree is the list `Navigable` walks while it shows), the
    /// diff keys are the panes' own. `true` when `id` was one of these.
    pub(super) fn commit_files_command(&mut self, id: &str) -> bool {
        let Some(cf) = self.commit_files.as_mut() else { return false };
        let before = cf.list.cursor();
        let depth_of = |r: &FileRow| match r {
            FileRow::Folder { depth, .. } | FileRow::File { depth, .. } => *depth,
        };
        match id {
            "back" => self.commit_files = None,
            "tree.in" => {
                if let Some(FileRow::Folder { path, folded: true, .. }) =
                    cf.rows.get(cf.list.cursor())
                {
                    let p = path.clone();
                    cf.folded.remove(&p);
                    cf.rebuild();
                }
            }
            // Fold an open folder; otherwise go to the parent folder; at the top, back to the commits.
            "tree.collapse" => match cf.rows.get(cf.list.cursor()) {
                Some(FileRow::Folder { path, folded: false, .. }) => {
                    let p = path.clone();
                    cf.folded.insert(p);
                    cf.rebuild();
                }
                Some(row) if depth_of(row) > 0 => {
                    let want = depth_of(row) - 1;
                    if let Some(i) = cf.rows[..cf.list.cursor()]
                        .iter()
                        .rposition(|r| matches!(r, FileRow::Folder { .. }) && depth_of(r) == want)
                    {
                        cf.list.set_cursor(i);
                    }
                }
                _ => self.commit_files = None,
            },
            _ => return false,
        }
        if self.commit_files.as_ref().is_some_and(|cf| cf.list.cursor() != before) {
            self.preview_scroll.reset();
        }
        true
    }

    /// Fold or unfold the file whose header is at (or above) the top of the diff.
    pub(super) fn fold_file(&mut self) {
        let Some(p) = &self.preview else { return };
        let at = p
            .anchors
            .files
            .iter()
            .rposition(|&m| m <= self.preview_scroll.offset())
            .or(if p.anchors.files.is_empty() { None } else { Some(0) });
        if let Some(path) = at.and_then(|i| p.anchors.paths.get(i)).cloned() {
            self.preview_view.folds.toggle(&path);
            self.preview = None;
        }
    }

    /// Moves the diff scroll to the next hunk or file after the current scroll position.
    pub(super) fn jump_to_next_mark(&mut self, mark: DiffMark) {
        let Some(p) = &self.preview else { return };
        let marks = match mark {
            DiffMark::Hunk => &p.anchors.hunks,
            DiffMark::File => &p.anchors.files,
        };
        if let Some(row) = pv::diff::Anchors::next(marks, self.preview_scroll.offset()) {
            self.preview_scroll.to(row);
        }
    }

    /// Moves the diff scroll to the previous hunk or file before the current scroll position.
    pub(super) fn jump_to_prev_mark(&mut self, mark: DiffMark) {
        let Some(p) = &self.preview else { return };
        let marks = match mark {
            DiffMark::Hunk => &p.anchors.hunks,
            DiffMark::File => &p.anchors.files,
        };
        if let Some(row) = pv::diff::Anchors::prev(marks, self.preview_scroll.offset()) {
            self.preview_scroll.to(row);
        }
    }
}
