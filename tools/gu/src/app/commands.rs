//! Running a command by id: the shared dispatch. Each feature handles its own ids.

use super::*;

impl App {
    /// Run a command by id: what a key, the leader menu or the palette resolves to.
    pub fn run_id(&mut self, id: &'static str) -> Outcome {
        if self.shows_commit_files() && self.commit_files_command(id) {
            return Outcome::Continue;
        }
        match id {
            "quit" => return Outcome::Quit,
            "repo.up" => self.repo_up(),
            "back" => {
                // Esc: clear a search first, then go back to the Status tab.
                if self.work {
                    self.work = false;
                } else if self.compare.is_some() {
                    self.compare = None;
                } else if self.search.is_some() {
                    self.search = None;
                } else {
                    self.select_tab(Tab::Status);
                }
            }
            _ => {
                let handled = self.search_command(id)
                    || self.filter_command(id)
                    || self.focus_command(id)
                    || self.switch_command(id)
                    || self.remote_command(id)
                    || self.operation_command(id)
                    || self.view_command(id)
                    || self.preview_command(id);
                if !handled {
                    self.pane_command(id);
                }
            }
        }
        Outcome::Continue
    }

    /// The commands that act on what is highlighted in the focused pane.
    pub(super) fn pane_command(&mut self, id: &str) {
        match self.focus {
            Focus::Branches => self.branch_command(id),
            Focus::Commits => self.commit_command(id),
            Focus::Stashes => self.stash_command(id),
            Focus::Submodules => self.submodule_command(id),
            _ => {}
        }
    }

    /// Turn what the Files panel asked for into a reload, a screen change or a `Outcome` for the host.
    pub(super) fn files_command(&mut self, command: PanelOutcome) -> Outcome {
        match command {
            PanelOutcome::Close => Outcome::Quit,
            PanelOutcome::Open(path) => Outcome::Edit(path),
            PanelOutcome::Changed => {
                self.reload_history();
                Outcome::Continue
            }
            PanelOutcome::Palette => Outcome::Palette,
            PanelOutcome::Help => Outcome::Help,
            PanelOutcome::Command(id) => self.run_id(id),
            PanelOutcome::None => Outcome::Continue,
        }
    }
}
