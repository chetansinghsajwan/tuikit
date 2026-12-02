//! Loading: history, status, refs and the commit list.

use super::*;

impl App {
    /// Reload refs, commits, stashes and submodules from the repository, keeping each cursor in
    /// range.
    pub(super) fn reload_history(&mut self) {
        if let Some(repo) = Repo::discover(&self.root) {
            self.repo = repo;
        }

        // The first failed read; every list whose read failed stays as it was.
        let mut failure: Option<String> = None;

        let mut refs = match self.repo.refs() {
            Ok(refs) => refs,
            Err(e) => {
                note_failure("refs", &e, &mut failure);
                self.branches.clone()
            }
        };
        // Local branches first (the checked-out one on top), then remotes, then tags.
        let rank = |r: &RefInfo| match r.kind {
            RefKind::Branch => 0,
            RefKind::Remote => 1,
            RefKind::Tag => 2,
        };
        refs.sort_by(|a, b| {
            rank(a).cmp(&rank(b)).then(b.is_head.cmp(&a.is_head)).then(b.time.cmp(&a.time))
        });

        // The row the cursor is on, by identity (before the refs change under it).
        let keep = self.ref_row_id(self.lists[0].cursor());
        self.branches = refs;

        // The commits are only loaded while their tab is shown.
        let limit = TAB_LOG_LIMIT;
        let commits = if self.tab != Tab::Commits {
            Ok(Vec::new())
        } else if self.filter.branches.len() == 1 {
            self.repo.commits_from(&self.filter.branches[0], limit)
        } else if !self.filter.branches.is_empty() {
            // Several branches: their histories together, each commit once.
            let mut all: Vec<CommitInfo> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            let mut failed = None;
            for b in &self.filter.branches {
                match self.repo.commits_from(b, limit) {
                    Ok(commits) => {
                        for k in commits {
                            if seen.insert(k.oid.clone()) {
                                all.push(k);
                            }
                        }
                    }
                    Err(e) => {
                        failed = Some(e);
                        break;
                    }
                }
            }
            match failed {
                Some(e) => Err(e),
                None => {
                    all.sort_by_key(|a| std::cmp::Reverse(a.time));
                    all.truncate(limit);
                    Ok(git_core::topo_order(all))
                }
            }
        } else if self.all_branches {
            self.repo.commits_all(limit)
        } else {
            self.repo.commits(limit)
        };

        match commits {
            Ok(mut commits) => {
                if self.filter.active() {
                    let filter = self.filter.clone();
                    commits = git_core::simplify(commits, move |c| filter.keeps(c));
                }
                self.commits = commits;
            }
            Err(e) => note_failure("commits", &e, &mut failure),
        }

        self.graph_rows = if self.graph { git_core::graph(&self.commits) } else { Vec::new() };
        self.graph_w =
            self.graph_rows.iter().map(|r| r.cells.len()).max().unwrap_or(0).min(GRAPH_MAX);

        self.labels.clear();
        for r in &self.branches {
            self.labels.entry(r.oid.clone()).or_default().push(r.clone());
        }

        self.author_w = AUTHOR_COL;
        // The refs column is measured again on the next draw.
        self.refs_need = None;
        match self.repo.stashes() {
            Ok(stashes) => self.stashes = stashes,
            Err(e) => note_failure("stashes", &e, &mut failure),
        }
        match self.repo.submodules() {
            Ok(submodules) => self.submodules = submodules,
            Err(e) => note_failure("submodules", &e, &mut failure),
        }
        self.build_ref_rows(keep);

        for (i, len) in
            [self.ref_rows.len(), self.commits.len(), self.stashes.len(), self.submodules.len()]
                .into_iter()
                .enumerate()
        {
            self.lists[i].set_len(len);
        }
        self.preview = None;

        if let Some(msg) = failure {
            self.show_message(msg, true);
        }
    }

    /// Reload the changed files and the history, after anything may have changed.
    pub(super) fn reload_all(&mut self) {
        self.files.refresh();
        self.reload_history();
    }

    /// Call after the editor the host opened for `Outcome::Edit` returns.
    pub fn edited(&mut self, ok: bool) {
        self.reload_all();
        if !ok {
            self.show_message("the editor exited with an error", true);
        }
    }

    /// Show a message in the status line (an error when `error` is set).
    pub(super) fn show_message(&mut self, msg: impl Into<String>, error: bool) {
        self.message = Some(ui::components::footer::Notice::new(msg, error));
    }

    /// The index of `focus` in `lists` and `maps`; `None` for the Files pane, which has its own.
    pub(super) fn list_index(focus: Focus) -> Option<usize> {
        match focus {
            Focus::Files => None,
            Focus::Branches => Some(0),
            Focus::Commits => Some(1),
            Focus::Stashes => Some(2),
            Focus::Submodules => Some(3),
        }
    }

    /// Run a git change, report the outcome, reload everything.
    pub(super) fn run(&mut self, ok: String, f: impl FnOnce(&Repo) -> Result<(), git_core::Error>) {
        match f(&self.repo) {
            Ok(()) => self.show_message(ok, false),
            Err(e) => self.show_message(e.to_string(), true),
        }
        self.reload_all();
    }
}

/// Logs a failed read of `what` and keeps the first failure as the message to show the user.
fn note_failure(what: &str, error: &git_core::Error, failure: &mut Option<String>) {
    log::warn!("cannot read the {what}: {error}");
    failure.get_or_insert_with(|| format!("cannot read the {what}: {error}"));
}
