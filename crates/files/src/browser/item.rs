//! Commands on the row under the cursor or the marked rows: open, mark, create, rename, delete,
//! copy, cut, paste, open with and bulk rename.

use super::*;

impl Browser {
    /// Runs one of this domain's commands by id.
    pub(super) fn run_item_command(&mut self, id: &str) -> Outcome {
        match id {
            "item.open" => {
                if let Some(row) = self.rows.get(self.table.cursor()) {
                    if row.is_dir {
                        self.toggle(Some(true));
                    } else {
                        return Outcome::Open(row.path.clone());
                    }
                }
            }
            "item.mark" => {
                if let Some(path) = self.current().map(Path::to_path_buf) {
                    self.marked.toggle(path);
                    self.table.move_by(1);
                }
            }
            "item.create" => {
                self.mode = Mode::Prompt(PromptKind::Create(self.target_dir()), Input::default())
            }
            "item.rename" => {
                if let Some(row) = self.rows.get(self.table.cursor()) {
                    self.mode = Mode::Prompt(
                        PromptKind::Rename(row.path.clone()),
                        Input::new(row.name.clone()),
                    );
                }
            }
            "item.delete" | "item.delete_forever" => {
                let targets = self.targets();
                if !targets.is_empty() {
                    self.mode = Mode::Confirm(
                        if id == "item.delete" { ConfirmKind::Trash } else { ConfirmKind::Delete },
                        targets,
                    );
                }
            }
            "item.copy" | "item.cut" => {
                let paths = self.targets();
                if !paths.is_empty() {
                    let (n, cut) = (paths.len(), id == "item.cut");
                    self.clip = Some(Clip { paths, cut });
                    self.marked.clear();
                    self.show_message(
                        format!(
                            "{} {n} item{}",
                            if cut { "cut" } else { "yanked" },
                            if n == 1 { "" } else { "s" }
                        ),
                        false,
                    );
                }
            }
            "item.paste" => return self.paste(),
            "item.open_with" => {
                if let Some(row) = self.rows.get(self.table.cursor()) {
                    let path = row.path.clone();
                    let openers = utils::open::openers();
                    let mut names: Vec<String> = openers.iter().map(|o| o.name.clone()).collect();
                    names.push("other command".into());
                    let choose = ui::components::choose::Choose::new("open with", names);
                    self.mode = Mode::Choose(path, choose, openers);
                }
            }
            "item.bulk_rename" => {
                let t = self.targets();
                if !t.is_empty() {
                    return Outcome::BulkRename(t);
                }
            }
            _ => {}
        }
        Outcome::None
    }
}
