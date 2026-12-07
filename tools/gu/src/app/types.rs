//! The kinds of things the screen holds: focus, modes, prompts, rows, filters.

use super::*;

/// How many commits the Commits tab loads.
pub(super) const TAB_LOG_LIMIT: usize = 3000;

/// Most cells (two per lane) the graph column may take.
pub(super) const GRAPH_MAX: usize = 24;

/// What the screen decided after an event, for `finish` to turn into a runner request.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing more to do.
    Continue,

    /// Leave the screen.
    Quit,

    /// Open this file in the editor (the host suspends the screen), then call `edited`.
    Edit(PathBuf),

    /// The user asked for the command palette: the runner lists the focused pane's commands.
    Palette,

    /// The user asked for the keys help.
    Help,
}

/// The pane that has the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    Files,
    Branches,
    Commits,
    Stashes,
    Submodules,
}

/// The panes of each tab, in focus order.
pub(super) const STATUS_PANES: [Focus; 1] = [Focus::Files];
pub(super) const COMMITS_PANES: [Focus; 1] = [Focus::Commits];
pub(super) const REFS_PANES: [Focus; 3] = [Focus::Branches, Focus::Stashes, Focus::Submodules];

/// What the one-line prompt in the status bar is asking for.
pub(super) enum PromptKind {
    /// Search the commits.
    Search,
    NewBranch,
    NewStash,

    /// Rename this local branch.
    RenameBranch(String),

    /// Rename this tag, this remote branch (`origin/topic`), this remote, or every branch or tag under a folder.
    RenameTag(String),
    RenameRemoteBranch(String),
    RenameRemote(String),
    RenameFolder {
        kind: RefKind,
        prefix: String,
    },

    /// A branch at this commit.
    BranchAt(String),

    /// A tag at this commit.
    TagAt(String),

    /// A new message for the last commit.
    Reword(String),

    /// Check out a branch, tag, remote branch or commit by name.
    SwitchTo,

    /// Add a submodule: the URL, and optionally the path after a space.
    AddSubmodule,

    /// Amend the last commit with what is staged, with this message (the old one is the value).
    Amend(String),

    /// The folder of the new work tree where `target` is checked out and `source` merged in.
    MergeWorkTree {
        source: String,
        target: String,
    },
}

impl PromptKind {
    /// The title of the popup that asks this, or `None` for the commit search, which stays in the
    /// status bar because the list changes as you type.
    pub(super) fn popup_title(&self) -> Option<&'static str> {
        Some(match self {
            PromptKind::Search => return None,
            PromptKind::NewBranch => "new branch",
            PromptKind::NewStash => "stash message",
            PromptKind::RenameBranch(_) => "rename branch",
            PromptKind::RenameTag(_) => "rename tag",
            PromptKind::RenameRemote(_) => "rename remote",
            PromptKind::RenameRemoteBranch(_) => "rename on the remote",
            PromptKind::RenameFolder { .. } => "rename folder",
            PromptKind::BranchAt(_) => "new branch here",
            PromptKind::TagAt(_) => "tag name",
            PromptKind::Reword(_) => "message",
            PromptKind::Amend(_) => "amend with message",
            PromptKind::SwitchTo => "switch to (branch, tag or commit)",
            PromptKind::AddSubmodule => "submodule url [path]",
            PromptKind::MergeWorkTree { .. } => "work tree folder",
        })
    }
}

/// The change waiting for a yes or no in the status bar.
pub(super) enum Confirm {
    DeleteBranch {
        name: String,
        force: bool,
    },
    Merge(String),
    DropStash(usize),
    Rebase(String),
    Revert(String),
    Reset {
        oid: String,
        mode: ResetMode,
    },
    ForcePush,

    /// Delete a tag.
    DeleteTag(String),

    /// Delete a branch on its remote (`origin/topic`).
    DeleteRemote(String),

    /// Remove a submodule (by path): its work tree goes too.
    RemoveSubmodule(String),
}

/// A git command talking to a remote, running on its own thread.
pub(super) type Job = ui::job::Job<Result<(), git::Error>>;

/// The tabs: the changed files, the full commit graph, and the refs (branches, tags, stashes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Status,
    Commits,
    Refs,
}

/// What the keys do right now: normal use, a prompt, a confirm question or the filter popup.
pub(super) enum Mode {
    Normal,
    Prompt(PromptKind, Input),
    Confirm(Confirm),

    /// The filter popup.
    Popup(ui::components::multi::Multi),

    /// The merge popup: which branch, into which branch.
    Merge(ui::components::form::Form),

    /// A merge that stopped, and the chooser of what to do about it.
    MergeStopped(MergeStop, ui::components::choose::Choose),
}

/// A row of the Refs tree: a section (Branches, Remotes, Tags), a folder (`feature/`, `origin/`) or a ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RefRow {
    Section {
        key: String,
        label: &'static str,
        count: usize,
    },
    Folder {
        key: String,
        name: String,
        depth: usize,
        count: usize,
    },

    /// `index` into `branches`; `name` is the last path part.
    Item {
        index: usize,
        name: String,
        depth: usize,
    },
}

/// Which columns of the Commits table show (`v` menu).
#[derive(Clone, Copy)]
pub(super) struct Columns {
    pub(super) show_hash: bool,
    pub(super) show_author: bool,

    /// Authors as full names instead of two initials.
    pub(super) show_author_name: bool,
    pub(super) show_refs: bool,
    pub(super) show_subject: bool,
    pub(super) show_relative_time: bool,
    pub(super) show_absolute_time: bool,
}

impl Default for Columns {
    fn default() -> Self {
        Columns {
            show_hash: true,
            show_author: true,
            show_author_name: false,
            show_refs: true,
            show_subject: true,
            show_relative_time: true,
            show_absolute_time: false,
        }
    }
}

/// The files of one commit, as a folder tree (Commits tab, `l` on a commit); the diff of the one under the
/// cursor shows beside it.
pub(super) struct CommitFiles {
    pub(super) oid: String,
    pub(super) short: String,
    pub(super) subject: String,
    pub(super) changes: Vec<git::FileChange>,
    pub(super) rows: Vec<FileRow>,
    pub(super) list: Table,
    pub(super) folded: std::collections::HashSet<String>,
}

/// A row of the commit's file tree: a folder or a changed file.
pub(super) enum FileRow {
    Folder { path: String, label: String, depth: usize, count: usize, folded: bool },
    File { change: git::FileChange, depth: usize },
}

impl FileRow {
    /// The path the row stands for, so the cursor can be kept on it after a rebuild.
    pub(super) fn path(&self) -> &str {
        match self {
            FileRow::Folder { path, .. } => path,
            FileRow::File { change, .. } => &change.path,
        }
    }
}

/// A folder of the commit's file tree while it is being built.
#[derive(Default)]
pub(super) struct FileNode {
    pub(super) dirs: std::collections::BTreeMap<String, FileNode>,
    pub(super) files: Vec<git::FileChange>,
}

impl FileNode {
    /// Every file below this folder, however deep.
    pub(super) fn count(&self) -> usize {
        self.files.len() + self.dirs.values().map(FileNode::count).sum::<usize>()
    }
}

impl CommitFiles {
    /// Sort the changes by path and build the first tree.
    pub(super) fn new(
        oid: String,
        short: String,
        subject: String,
        mut changes: Vec<git::FileChange>,
    ) -> CommitFiles {
        changes.sort_by(|a, b| a.path.cmp(&b.path));
        let mut cf = CommitFiles {
            oid,
            short,
            subject,
            changes,
            rows: Vec::new(),
            list: Table::new(),
            folded: Default::default(),
        };
        cf.rebuild();
        cf
    }

    /// Rebuild the tree rows from the changes and the folded folders, keeping the cursor on its
    /// row.
    pub(super) fn rebuild(&mut self) {
        let keep = self.rows.get(self.list.cursor()).map(|r| r.path().to_string());
        let mut root = FileNode::default();
        for c in &self.changes {
            let mut node = &mut root;
            let mut parts: Vec<&str> = c.path.split('/').collect();
            parts.pop();
            for part in parts {
                node = node.dirs.entry(part.to_string()).or_default();
            }
            node.files.push(c.clone());
        }
        let mut rows = Vec::new();

        /// Add the folders and files of `node` as rows, joining single-folder chains and skipping
        /// folded ones.
        fn push(
            node: &FileNode,
            prefix: &str,
            depth: usize,
            folded: &std::collections::HashSet<String>,
            rows: &mut Vec<FileRow>,
        ) {
            for (name, child) in &node.dirs {
                let (mut label, mut child, mut path) = (
                    name.clone(),
                    child,
                    if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") },
                );
                // A folder with nothing but one folder in it joins it: `src/lib`.
                while child.files.is_empty() && child.dirs.len() == 1 {
                    let (n, c) = child.dirs.iter().next().expect("one folder");
                    label = format!("{label}/{n}");
                    path = format!("{path}/{n}");
                    child = c;
                }
                let is_folded = folded.contains(&path);
                rows.push(FileRow::Folder {
                    path: path.clone(),
                    label,
                    depth,
                    count: child.count(),
                    folded: is_folded,
                });
                if !is_folded {
                    push(child, &path, depth + 1, folded, rows);
                }
            }
            for change in &node.files {
                rows.push(FileRow::File { change: change.clone(), depth });
            }
        }
        push(&root, "", 0, &self.folded, &mut rows);
        self.rows = rows;
        let at = keep
            .and_then(|p| self.rows.iter().position(|r| r.path() == p))
            .unwrap_or(self.list.cursor());
        self.list.set_len(self.rows.len());
        self.list.set_cursor(at);
    }

    /// The path of the row under the cursor (a folder's covers every file below it).
    pub(super) fn current_path(&self) -> Option<&str> {
        self.rows.get(self.list.cursor()).map(FileRow::path)
    }
}

/// What narrows the commit list. The graph is drawn from what is left.
#[derive(Default, Clone)]
pub(super) struct Filter {
    pub(super) text: String,

    /// Commits by any of these authors.
    pub(super) authors: Vec<String>,

    /// Only the history of these branches or tags (all of them together).
    pub(super) branches: Vec<String>,

    /// Commits whose subject starts with any of these categories (`fix`, `feat`).
    pub(super) categories: Vec<String>,

    /// As typed (`7d`) and as seconds since the epoch.
    pub(super) since: Option<(String, i64)>,
}

impl Filter {
    /// Whether any part of the filter is set.
    pub(super) fn active(&self) -> bool {
        !self.text.is_empty()
            || !self.authors.is_empty()
            || !self.branches.is_empty()
            || !self.categories.is_empty()
            || self.since.is_some()
    }

    /// The parts that are set, as `(what, value)` for the filter bar and the popup.
    pub(super) fn parts(&self) -> Vec<(&'static str, String)> {
        let mut parts = Vec::new();
        if !self.branches.is_empty() {
            parts.push(("branch", self.branches.join(", ")));
        }
        if !self.authors.is_empty() {
            parts.push(("author", self.authors.join(", ")));
        }
        if !self.categories.is_empty() {
            parts.push(("category", self.categories.join(", ")));
        }
        if !self.text.is_empty() {
            parts.push(("message", self.text.clone()));
        }
        if let Some((s, _)) = &self.since {
            parts.push(("since", s.clone()));
        }
        parts
    }

    /// Whether commit `c` passes every part of the filter that is set.
    pub(super) fn keeps(&self, c: &CommitInfo) -> bool {
        (self.text.is_empty() || c.message.to_lowercase().contains(&self.text.to_lowercase()))
            && (self.authors.is_empty()
                || self.authors.iter().any(|a| a.eq_ignore_ascii_case(&c.author)))
            && (self.categories.is_empty()
                || ui::subject::category_word(&c.subject)
                    .is_some_and(|w| self.categories.contains(&w)))
            && self.since.as_ref().is_none_or(|(_, t)| c.time >= *t)
    }
}

/// Seconds since the epoch for `7d`, `2w`, `3m` (30 days), `1y` or `2026-10-01`; `now` is the current time.
pub(super) fn parse_since(text: &str, now: i64) -> Option<i64> {
    let text = text.trim();

    let (digits, unit) =
        text.split_at(text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len()));
    if let (Ok(n), Some(secs)) = (
        digits.parse::<i64>(),
        match unit {
            "d" => Some(86_400),
            "w" => Some(7 * 86_400),
            "m" => Some(30 * 86_400),
            "y" => Some(365 * 86_400),
            _ => None,
        },
    ) {
        return Some(now - n * secs);
    }

    // A date: days since 1970-01-01 by the civil-calendar formula.
    let mut it = text.split('-').map(|p| p.parse::<i64>());
    let (Some(Ok(y)), Some(Ok(m)), Some(Ok(d)), None) =
        (it.next(), it.next(), it.next(), it.next())
    else {
        return None;
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }

    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;

    Some((era * 146_097 + doe - 719_468) * 86_400)
}

/// What a diff jump moves to: the next or previous hunk, or the next or previous file.
#[derive(Clone, Copy)]
pub(super) enum DiffMark {
    Hunk,
    File,
}

pub(super) use ui::components::table::Table;

/// The diff text drawn in the preview, kept until another entry is highlighted or the width
/// changes.
pub(super) struct Preview {
    pub(super) key: (Focus, String, u16),
    pub(super) lines: Vec<Line<'static>>,

    /// Where the files and hunks of the patch start (for the jump keys).
    pub(super) anchors: pv::diff::Anchors,
}
