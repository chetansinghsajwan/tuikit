//! The `App` state of the screen; its behaviour is split over the submodules below.

use app::{Host, Navigable, Request, Tabbed};
use git_core::{
    CommitInfo, Operation, RefInfo, RefKind, Repo, ResetMode, StashInfo, SubmoduleInfo,
};
use git_panel::{Outcome as PanelOutcome, Panel};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use std::io;
use std::path::{Path, PathBuf};
use tui_input::Input;
use ui::components::footer::Footer;
use ui::prompt::Typed;
use ui::{Component, Pane, Theme};

/// Running commands by id.
mod commands;

/// Branches, tags and remote branches.
mod branches;

/// Commits.
mod commits;

/// Loading history, status, refs and the commit list.
mod data;

/// The commit filter popup.
mod filter;

/// Which pane has the focus.
mod focus;

/// Remote commands on their own thread and the status line's operation.
mod jobs;

/// The input modes: prompt, question, popup.
mod modes;

/// Small drawing helpers: ref pills, author colors, widths.
mod pills;

/// The Refs tab's tree and the files of a commit.
mod refs;

/// Fetch, pull and push.
mod remote;

/// Drawing the tabs and their panes.
mod render;

/// Tabs, focus and commit search.
mod search;

/// Stashes.
mod stashes;

/// The commands of the Submodules pane.
mod submodule;

/// The kinds of things the screen holds: focus, modes, prompts, rows, filters.
mod types;

/// How the list and the preview are drawn.
mod view;
use pills::*;
pub use types::Outcome;
use types::*;

/// The whole git screen: the repository, what is loaded from it, and the UI state of every tab.
pub struct App {
    root: PathBuf,
    repo: Repo,
    files: Panel,
    branches: Vec<RefInfo>,
    commits: Vec<CommitInfo>,
    stashes: Vec<StashInfo>,
    submodules: Vec<SubmoduleInfo>,

    /// The repos opened above this one (entering a submodule pushes, `leader U` pops).
    parents: Vec<PathBuf>,

    /// Cursor and scroll of the branches, commits, stashes and submodules panes.
    lists: [Table; 4],
    focus: Focus,
    mode: Mode,
    message: Option<ui::components::footer::Notice>,
    preview: Option<Preview>,
    preview_scroll: ui::scroll::PreviewScroll,

    /// How the preview is drawn: whitespace changes shown or ignored, and the files folded by hand.
    preview_view: pv::View,

    /// The commit whose files were folded by hand (another commit starts with none).
    folded_commit: Option<String>,

    /// A fetch, pull or push in progress.
    job: Option<Job>,

    /// The commit graph column in the Commits pane, and whether it covers every branch.
    graph: bool,
    all_branches: bool,
    graph_rows: Vec<git_core::GraphRow>,
    graph_w: usize,

    /// Width of the refs column in the Commits table.
    refs_w: usize,

    /// The width every ref of the widest commit needs together (the refs column is sized from it);
    /// measured on the first draw after a reload, as it needs the icons of the context.
    refs_need: Option<usize>,

    /// The columns shown, and the width of the author names.
    cols: Columns,
    author_w: usize,

    /// The refs as the tree the Refs pane shows, and which sections and folders are folded.
    ref_rows: Vec<RefRow>,
    folded: std::collections::HashSet<String>,

    /// The refs (branches, tags) pointing at each commit, by hash, for the labels.
    labels: std::collections::HashMap<String, Vec<RefInfo>>,
    tab: Tab,

    /// The Commits tab shows the diff of the commit under the cursor beside the list.
    detail: bool,

    /// The commit marked to compare with: the preview shows its diff against the highlighted commit.
    compare: Option<String>,

    /// The preview shows the diff from the highlighted commit to the work tree.
    work: bool,

    /// The current commit search.
    search: Option<String>,
    filter: Filter,

    /// The files of the commit being explored, when there is one.
    commit_files: Option<CommitFiles>,

    /// The options offered while a filter prompt is open.
    suggest: ui::prompt::Suggest,

    /// Changes made outside this screen (a commit in another terminal, a saved file) reload it.
    watch: Option<ui::watch::Watch>,
}

impl App {
    /// The screen for the repository containing `dir`; `None` if there is none.
    pub fn new(dir: &Path) -> Option<App> {
        let repo = Repo::discover(dir)?;
        let root = repo.root().to_path_buf();
        let watch = ui::watch::Watch::new(&root, || {});

        let mut files = Panel::new(dir)?;
        files.set_title("Files");
        let mut app = App {
            root,
            repo,
            files,
            branches: Vec::new(),
            commits: Vec::new(),
            stashes: Vec::new(),
            submodules: Vec::new(),
            parents: Vec::new(),
            lists: Default::default(),
            focus: Focus::Files,
            mode: Mode::Normal,
            message: None,
            preview: None,
            preview_scroll: Default::default(),
            preview_view: pv::View::default(),
            folded_commit: None,
            job: None,
            graph: true,
            all_branches: true,
            graph_rows: Vec::new(),
            graph_w: 0,
            refs_w: 0,
            refs_need: None,
            cols: Columns::default(),
            author_w: 0,
            ref_rows: Vec::new(),
            folded: Default::default(),
            labels: Default::default(),
            tab: Tab::Status,
            detail: false,
            compare: None,
            work: false,
            search: None,
            filter: Filter::default(),
            commit_files: None,
            suggest: Default::default(),
            watch,
        };
        app.reload_all();
        // The Refs pane starts on the checked-out branch.
        if let Some(i) = app
            .ref_rows
            .iter()
            .position(|r| matches!(r, RefRow::Item { index, .. } if app.branches[*index].is_head))
        {
            app.lists[0].set_cursor(i);
        }
        Some(app)
    }
}

/// Lets the shared app runner host the screen: it owns the keymaps, the help, the palette and the
/// terminal; the screen draws and runs its own commands.
impl app::App for App {
    /// A path inside the repository (the current directory when none is given).
    type Args = Option<PathBuf>;
    type Error = io::Error;

    /// Opens the repository containing the path.
    fn init(dir: Option<PathBuf>) -> io::Result<App> {
        let dir = dir.map(Ok).unwrap_or_else(std::env::current_dir)?;
        App::new(&dir)
            .ok_or_else(|| io::Error::other(format!("not a git repository: {}", dir.display())))
    }

    fn contexts(&self) -> Vec<ui::keys::Commands> {
        crate::keys::contexts()
    }

    fn groups(&self) -> &'static [ui::keys::Group] {
        crate::keys::GROUPS
    }

    fn tick_interval(&self) -> std::time::Duration {
        std::time::Duration::from_millis(200)
    }

    fn render(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        App::render(self, cx, area, buf);
    }

    fn captures_input(&self, ev: &Event) -> bool {
        self.takes(ev)
    }

    fn on_event(&mut self, ev: &Event, host: &mut dyn Host) -> Request {
        let quit = self.typing(ev);
        self.finish(quit, host)
    }

    /// The Files panel's own commands run on the panel, every other one here.
    fn run_command(&mut self, id: &'static str, host: &mut dyn Host) -> Request {
        let quit = if self.focus == Focus::Files && git_panel::keys::is_own_command(id) {
            let command = self.files.run(id);
            self.files_command(command)
        } else {
            self.run_id(id)
        };
        self.finish(quit, host)
    }

    fn on_keypress(&mut self) {
        self.message = None;
        self.files.clear_message();
    }

    fn on_unbound_keys(&mut self, keys: &str) {
        let text = format!("{keys} is not bound");
        if self.focus == Focus::Files {
            self.files.notify(text, true);
        } else {
            self.show_message(text, true);
        }
    }

    fn on_tick(&mut self) -> bool {
        App::tick(self)
    }

    fn navigable(&mut self) -> Option<&mut dyn Navigable> {
        Some(self)
    }

    fn tabbed(&mut self) -> Option<&mut dyn Tabbed> {
        Some(self)
    }

    /// The diff of the pane that has the focus.
    fn preview_scroll(&mut self) -> Option<&mut ui::scroll::PreviewScroll> {
        if self.focus == Focus::Files {
            Some(self.files.preview_scroll())
        } else {
            Some(&mut self.preview_scroll)
        }
    }

    /// The focused pane: Files is context 0, the list panes follow.
    fn context(&self) -> usize {
        if self.shows_commit_files() {
            return crate::keys::COMMIT_FILES_CONTEXT;
        }
        Self::list_index(self.focus).map_or(0, |i| i + 1)
    }
}

impl App {
    /// Turns what the screen decided into what the runner understands; an edit hands the terminal
    /// to the editor and reloads when it returns.
    fn finish(&mut self, quit: Outcome, host: &mut dyn Host) -> Request {
        match quit {
            Outcome::Continue => Request::None,
            Outcome::Quit => Request::Quit,
            Outcome::Palette => Request::Palette,
            Outcome::Help => Request::Help,
            Outcome::Edit(path) => {
                log::info!("edits {}", path.display());
                let ok = app::with_suspended(host, || {
                    let editor = std::env::var("VISUAL")
                        .or_else(|_| std::env::var("EDITOR"))
                        .unwrap_or_else(|_| "vi".into());
                    std::process::Command::new("sh")
                        .arg("-c")
                        .arg(format!("{editor} {}", ui::popup::quote(&path.to_string_lossy())))
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false)
                })
                .unwrap_or(false);
                self.edited(ok);
                Request::None
            }
        }
    }
}

/// The Status, Commits and Refs tabs are fixed: they are visited, never opened or closed.
impl Tabbed for App {
    fn tab_next(&mut self) {
        self.select_tab(match self.tab {
            Tab::Status => Tab::Commits,
            Tab::Commits => Tab::Refs,
            Tab::Refs => Tab::Status,
        });
    }

    fn tab_prev(&mut self) {
        self.select_tab(match self.tab {
            Tab::Status => Tab::Refs,
            Tab::Commits => Tab::Status,
            Tab::Refs => Tab::Commits,
        });
    }

    fn tab_select(&mut self, index: usize) {
        match index {
            0 => self.select_tab(Tab::Status),
            1 => self.select_tab(Tab::Commits),
            2 => self.select_tab(Tab::Refs),
            _ => {}
        }
    }
}

/// The cursor of the focused pane is what the shared movement walks; the Files pane is the git
/// panel's own list. A move resets the preview's scroll.
impl Navigable for App {
    fn move_by(&mut self, delta: isize) {
        self.focused_list().move_by(delta);
        self.preview_scroll.reset();
    }

    fn page_row_count(&self) -> usize {
        if self.tab == Tab::Commits
            && let Some(cf) = &self.commit_files
        {
            return cf.list.page_row_count();
        }
        match Self::list_index(self.focus) {
            Some(li) => self.lists[li].page_row_count(),
            None => self.files.page_row_count(),
        }
    }

    fn move_to_top(&mut self) {
        self.focused_list().move_to_top();
        self.preview_scroll.reset();
    }

    fn move_to_bottom(&mut self) {
        self.focused_list().move_to_bottom();
        self.preview_scroll.reset();
    }
}

impl App {
    /// The list the movement walks: the files of a commit while they show, else the focused
    /// pane's (one of the app's own, or the git panel's).
    fn focused_list(&mut self) -> &mut dyn Navigable {
        if self.tab == Tab::Commits
            && let Some(cf) = self.commit_files.as_mut()
        {
            return &mut cf.list;
        }
        match Self::list_index(self.focus) {
            Some(li) => &mut self.lists[li],
            None => &mut self.files,
        }
    }
}

/// Tests of the screen.
#[cfg(test)]
mod tests;
