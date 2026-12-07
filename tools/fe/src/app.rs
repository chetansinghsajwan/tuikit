//! The standalone explorer: tabs of the shared `Browser`, a preview and properties pane, and the
//! //! hand-offs to the editor, `pick` and the system opener.

use app::{Host, Navigable, Request, Tabbed, with_overlay, with_suspended};
use files::meta::{self, DirSize, Meta};
use files::{Browser, BrowserOptions, Outcome, Search, ops};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::Event;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use ui::Pane;

/// What the command line asked for, passed from `main` so this module does not parse arguments.
pub struct Options {
    pub dir: PathBuf,
    pub chooser_file: Option<PathBuf>,
    pub cwd_file: Option<PathBuf>,
    pub hidden: bool,
    pub preview: bool,
    pub git: bool,
}

/// The last preview, kept until the cursor, the pane size or the file changes.
struct Preview {
    key: (PathBuf, u16, u16, bool),
    lines: Result<Vec<Line<'static>>, String>,
}

/// The state of the running explorer: its tabs, the preview cache and the properties pane.
pub struct App {
    opts: Options,
    tabs: ui::components::tabs::Tabs<Browser>,
    preview: Option<Preview>,
    scroll: ui::core::PreviewScroll,
    show_meta: bool,
    meta: Option<(PathBuf, std::io::Result<Meta>)>,
    dirsize: Option<DirSize>,

    /// The folder-size count last drawn, to see when it moved.
    shown: Option<(u64, bool)>,
}

impl app::App for App {
    type Args = Options;
    type Error = io::Error;

    /// Opens the explorer on the folder of `opts`.
    fn init(opts: Options) -> io::Result<App> {
        let dir = opts.dir.canonicalize()?;
        let browser_opts = browser_opts(&opts);
        Ok(App {
            tabs: ui::components::tabs::Tabs::new(Browser::new(dir, browser_opts)),
            preview: None,
            scroll: Default::default(),
            show_meta: true,
            meta: None,
            dirsize: None,
            shown: None,
            opts,
        })
    }

    fn commands(&self) -> keymap::Commands {
        let mut commands = files::keys::hosted_commands();
        commands.add(crate::commands::COMMANDS, crate::binds::DEFAULT_BINDINGS);
        commands
    }

    fn groups(&self) -> &'static [keymap::Group] {
        files::keys::GROUPS
    }

    fn tick_interval(&self) -> std::time::Duration {
        std::time::Duration::from_millis(100)
    }

    /// Writes the folder the explorer ended in to `--cwd-file`, so a shell can follow.
    fn finish(self) -> io::Result<u8> {
        if let Some(file) = &self.opts.cwd_file {
            fs::write(file, self.tabs.active().root().as_os_str().as_encoded_bytes())?;
        }
        Ok(0)
    }

    /// Draws the tab bar (when there are several tabs), the list and the preview.
    fn render(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        let mut body = area;

        // Draw the tab bar if there are several tabs, and reduce the body area.
        if self.tabs.count() > 1 {
            let bar = Rect { height: 1, ..area };
            body = Rect { y: area.y + 1, height: area.height.saturating_sub(1), ..area };
            self.tab_bar(bar, buf, cx);
        }

        let (list, preview): (Rect, Option<Rect>) = if self.opts.preview && body.width >= 60 {
            let [l, p] = ui::layout::main_preview(cx, body);
            (l, Some(p))
        } else {
            (body, None)
        };

        // Render after deciding the area for each piece.
        self.tabs.active_mut().render(list, buf, cx, true);
        if let Some(area) = preview {
            self.render_preview(area, buf, cx);
        }

        // The prompt floats over the whole screen, not just the list.
        self.tabs.active().render_overlay(area, buf, cx);

        self.shown = self.dirsize.as_ref().map(DirSize::state);
    }

    /// A prompt, a question or a bookmark wait is open, or a paste runs and the key cancels it.
    fn captures_input(&self, ev: &Event) -> bool {
        self.tabs.active().captures_input(ev)
    }

    /// The browser's own keys while it captures them.
    fn on_event(&mut self, ev: &Event, host: &mut dyn Host) -> Request {
        if self.tabs.active().captures_input(ev) {
            let command = self.browser().handle_captured(ev);
            return self.carry_out(command, host);
        }
        Request::None
    }

    /// The browser's commands run on the browser, the app's own (tabs, properties) here.
    fn run_command(&mut self, id: &'static str, host: &mut dyn Host) -> Request {
        if files::keys::is_own_command(id) {
            let command = self.browser().run(id);
            self.carry_out(command, host)
        } else {
            self.command(id);
            Request::None
        }
    }

    fn on_keypress(&mut self) {
        self.browser().clear_message();
    }

    fn on_unbound_keys(&mut self, keys: &str) {
        self.browser().notify(format!("{keys} is not bound"), true);
    }

    /// Lets the browser finish background work, and says when a folder count moved.
    fn on_tick(&mut self) -> bool {
        let props = self.dirsize.as_ref().map(DirSize::state) != self.shown;
        self.browser().tick() || props
    }

    fn navigable(&mut self) -> Option<&mut dyn Navigable> {
        Some(self.tabs.active_mut())
    }

    fn tabbed(&mut self) -> Option<&mut dyn Tabbed> {
        Some(self)
    }

    fn preview_scroll(&mut self) -> Option<&mut ui::core::PreviewScroll> {
        Some(&mut self.scroll)
    }
}

/// The explorer's tabs are browsers the user opens and closes.
impl Tabbed for App {
    fn tab_next(&mut self) {
        self.tabs.select_next();
    }

    fn tab_prev(&mut self) {
        self.tabs.select_prev();
    }

    fn tab_select(&mut self, index: usize) {
        self.tabs.select_at(index);
    }

    fn can_open_close_tabs(&self) -> bool {
        true
    }

    fn tab_open(&mut self) {
        let root = self.browser().root().to_path_buf();
        self.tabs.open_tab(Browser::new(root, browser_opts(&self.opts)));
    }

    fn tab_reopen(&mut self) {
        if !self.tabs.reopen_tab() {
            self.browser().notify("no closed tab to reopen", false);
        }
    }

    fn tab_duplicate(&mut self) {
        self.tab_open();
    }

    fn tab_move(&mut self, delta: isize) {
        self.tabs.move_active_tab(delta);
    }

    fn tab_close(&mut self) {
        if !self.tabs.close_tab() {
            self.browser().notify("this is the last tab (q quits)", false);
        }
    }
}

impl App {
    /// The browser of the active tab.
    fn browser(&mut self) -> &mut Browser {
        self.tabs.active_mut()
    }

    /// Carries out what the browser asked for: open, search, rename, close or a command.
    fn carry_out(&mut self, outcome: Outcome, host: &mut dyn Host) -> Request {
        match outcome {
            Outcome::Open(path) => {
                if let Some(file) = &self.opts.chooser_file {
                    if let Err(e) = fs::write(file, path.as_os_str().as_encoded_bytes()) {
                        self.browser().notify(e.to_string(), true);
                        return Request::None;
                    }
                    return Request::Quit;
                }
                let result =
                    with_suspended(host, || open(&path)).unwrap_or_else(|e| Err(e.to_string()));
                self.show_failure(result);
                self.browser().refresh();
            }
            Outcome::Close => {
                if !self.tabs.close_tab() {
                    return Request::Quit;
                }
            }
            Outcome::Search(kind) => {
                let root = self.browser().root().to_path_buf();
                if let Ok(Some(found)) = with_overlay(host, || search(&kind, &root)) {
                    self.browser().reveal(&found);
                }
            }
            Outcome::BulkRename(paths) => {
                let root = self.browser().root().to_path_buf();
                let result = with_suspended(host, || bulk_rename(&root, &paths))
                    .unwrap_or_else(|e| Err(e.to_string()));
                self.browser().clear_marks();
                self.browser().refresh();
                match result {
                    Ok(n) => self.browser().notify(
                        format!("renamed {n} item{}", if n == 1 { "" } else { "s" }),
                        false,
                    ),
                    Err(e) => self.browser().notify(e, true),
                }
            }
            Outcome::OpenWith(path, cmd) => {
                let result = with_suspended(host, || utils::open::with_command(&cmd, &path))
                    .unwrap_or_else(|e| Err(e.to_string()));
                self.show_failure(result);
                self.browser().refresh();
            }
            Outcome::Command(id) => self.command(id),
            Outcome::Help => return Request::Help,
            Outcome::Palette => return Request::Palette,
            Outcome::None | Outcome::Created { .. } | Outcome::Moved(_) | Outcome::Deleted(_) => {}
        }
        Request::None
    }

    /// A command of the app itself (the meta pane).
    fn command(&mut self, id: &str) {
        if id == "view.meta" {
            self.show_meta = !self.show_meta;
        }
    }

    /// Shows a failure from an external command as an error notice on the browser.
    fn show_failure(&mut self, result: Result<(), String>) {
        if let Err(e) = result {
            self.browser().notify(e, true);
        }
    }

    /// Draws the tab titles, shortened so they stay unique.
    fn tab_bar(&self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        let roots: Vec<&Path> = self.tabs.iter().map(|tab| tab.root()).collect();
        let labels: Vec<ui::components::tabs::Label> = ui::components::tabs::short_titles(&roots)
            .into_iter()
            .map(ui::components::tabs::Label::new)
            .collect();
        ui::components::tabs::render(area, buf, cx, &labels, self.tabs.active_index(), true);
    }

    /// Draws the preview pane for the file under the cursor, rebuilding the preview only when the
    /// file or the pane size changes.
    fn render_preview(&mut self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        let current = self.tabs.active().current().map(Path::to_path_buf);
        let theme = cx.theme;
        let area = self.render_meta(area, buf, current.as_deref(), cx);

        let title = current
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let pane = match current.as_deref() {
            Some(p) if p.is_dir() => Pane::new().title(&title).icon(theme.icons.dir(&title, false)),
            Some(_) => Pane::new().title(&title).icon(theme.icons.file(&title, false)),
            None => Pane::new().title(&title),
        };

        let inner = pane.draw(cx, area, buf);
        let Some(path) = current else { return };
        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let raw_tables = self.browser().preview_view().raw_tables;
        let key = (path.clone(), inner.width, inner.height, raw_tables);
        if self.preview.as_ref().is_none_or(|p| p.key != key) {
            // A file is drawn whole (up to `pv::SCROLLABLE_LINES`) so the pane can scroll; a folder is fitted to the pane.
            let opts = pv::Options {
                width: Some(inner.width),
                height: Some(if path.is_dir() { inner.height } else { pv::SCROLLABLE_LINES }),
                git: self.opts.git,
                focus: None,
            };
            let lines =
                pv::preview(pv::Source::Path(&path), cx, &opts, self.browser().preview_view())
                    .map(|made| made.lines)
                    .map_err(|e| e.to_string());
            if self.preview.as_ref().is_none_or(|p| p.key.0 != key.0) {
                self.scroll.reset();
            }
            self.preview = Some(Preview { key, lines });
        }

        let lines = match &self.preview.as_ref().expect("set above").lines {
            Ok(lines) => lines.clone(),
            Err(e) => vec![Line::from(Span::styled(
                e.clone(),
                Style::new().fg(theme.colors.muted.into()),
            ))],
        };

        self.scroll.view(inner, lines.len());
        Paragraph::new(self.scroll.window(&lines).to_vec()).render(inner, buf);
    }
}

/// Open with the editor (text) or the system opener (anything else).
fn open(path: &Path) -> Result<(), String> {
    if utils::file::is_text(path) {
        return utils::open::with_command(&utils::open::editor()?, path);
    }

    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    log::info!("opening {} with {opener}", path.display());
    Command::new(opener)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{opener}: {e}"))
}

/// Run `pick` over `root` and return the chosen path.
fn search(kind: &Search, root: &Path) -> Option<PathBuf> {
    let mut cmd = Command::new("pick");

    let (flag, dir) = match kind {
        Search::Files => ("--files", root),
        Search::Grep => ("--grep", root),
        Search::Here(dir) => ("--files", dir.as_path()),
    };
    cmd.arg(flag).arg(".");

    if matches!(kind, Search::Here(_)) {
        // Names in this folder only: its files and its folders, not what is below them.
        cmd.args(["--dirs", "--max-depth", "1", "--flat"]);
    }

    log::debug!("searching in {}", dir.display());
    let out = cmd
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .inspect_err(|e| log::warn!("pick did not start: {e}"))
        .ok()?;

    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next()?;
    // Grep results are `path:line:col:text`.
    let path = if *kind == Search::Grep { line.split(':').next()? } else { line };
    Some(dir.join(path.trim_end_matches('/')))
}

/// Edit the names in `$EDITOR`, then rename. Returns how many items changed.
fn bulk_rename(root: &Path, paths: &[PathBuf]) -> Result<usize, String> {
    let tmp = std::env::temp_dir().join(format!("files-rename-{}.txt", std::process::id()));
    fs::write(&tmp, ops::bulk_rename_text(root, paths)).map_err(|e| e.to_string())?;

    let edited = utils::open::editor()
        .and_then(|editor| utils::open::with_command(&editor, &tmp))
        .and_then(|()| fs::read_to_string(&tmp).map_err(|e| e.to_string()));
    let _ = fs::remove_file(&tmp);

    let moves = ops::plan_bulk_rename(root, paths, &edited?)?;
    ops::apply_moves(&moves).map_err(|e| e.to_string())?;
    log::info!("renamed {} items in bulk", moves.len());

    Ok(moves.len())
}

impl App {
    /// Draw the properties pane at the bottom of `area`; returns what is left for the preview.
    fn render_meta(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        current: Option<&Path>,
        cx: &ui::Context,
    ) -> Rect {
        if !self.show_meta {
            return area;
        }
        if self.meta.as_ref().map(|(p, _)| p.as_path()) != current {
            self.meta = current.map(|p| {
                let read = Meta::read(p);
                if let Err(e) = &read {
                    log::warn!("cannot read the properties of {}: {e}", p.display());
                }
                (p.to_path_buf(), read)
            });
            self.dirsize = match &self.meta {
                Some((p, Ok(m))) if m.is_dir => Some(DirSize::spawn(p.clone())),
                _ => None,
            };
        }
        let rows = match &self.meta {
            Some((_, Ok(m))) => m.height(),
            _ => 1,
        };
        let height = (rows + 2).min(area.height / 2);
        if height < 3 {
            return area;
        }
        let split = Rect { y: area.bottom() - height, height, ..area };
        let meta = self.meta.as_ref().map(|(_, m)| m.as_ref());
        meta::render(split, buf, cx, meta, self.dirsize.as_ref().map(DirSize::state));
        Rect { height: area.height - height, ..area }
    }
}

/// The browser options of a tab: the standalone app's columns. The runner owns the keys, so the
/// browser's own keymap stays empty of host commands.
fn browser_opts(o: &Options) -> BrowserOptions {
    BrowserOptions {
        hidden: o.hidden,
        git: o.git,
        columns: files::Columns::Full,
        ..BrowserOptions::default()
    }
}
