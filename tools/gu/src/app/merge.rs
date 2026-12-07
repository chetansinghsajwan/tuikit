//! Merging a branch into another branch, checked out or not: the popup that asks which two, and
//! what to do when the merge cannot finish by itself.

use super::*;
use git::MergeInto;
use ui::components::choose::{Choice, Choose};
use ui::components::form::{Answer, Form};

/// What the user can do about a merge that stopped, and what each choice does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum MergeFix {
    /// Check the target out here and merge, which leaves any conflicts in this work tree.
    CheckOutHere,

    /// Check the target out in a new work tree and merge there, leaving any conflicts for the
    /// user to resolve in that folder.
    NewWorkTree,

    /// Merge in the work tree that already has the target checked out.
    WorkTreeAt(PathBuf),
}

impl MergeFix {
    /// The row of the chooser for this fix.
    fn label(&self) -> String {
        match self {
            MergeFix::CheckOutHere => "check the target out here and merge".into(),
            MergeFix::NewWorkTree => {
                "merge in a new work tree (resolve the conflicts there)".into()
            }
            MergeFix::WorkTreeAt(path) => format!("merge in its work tree, {}", path.display()),
        }
    }
}

/// A merge that stopped: the two branches and the fixes on offer, in the order of the chooser.
#[derive(Debug)]
pub(super) struct MergeStop {
    pub(super) source: String,
    pub(super) target: String,
    pub(super) fixes: Vec<MergeFix>,
}

impl App {
    /// Opens the merge popup: the branch under the cursor is the source, the target is empty and
    /// its suggestions start with the checked-out branch.
    pub(super) fn open_merge(&mut self, source: &str) {
        let all: Vec<String> = self.branches.iter().map(|b| b.name.clone()).collect();

        let mut local: Vec<&RefInfo> =
            self.branches.iter().filter(|b| b.kind == RefKind::Branch).collect();
        local.sort_by_key(|b| !b.is_head);
        let targets: Vec<String> = local.iter().map(|b| b.name.clone()).collect();

        let form = Form::new("merge", &[("from", source), ("into", "")])
            .suggest(0, all)
            .suggest(1, targets);
        self.mode = Mode::Merge(form);
    }

    /// A key in the merge popup; on submit, merge.
    pub(super) fn merge_key(&mut self, mut form: Form, ev: &Event) {
        match form.key(ev) {
            Answer::Open => self.mode = Mode::Merge(form),
            Answer::Cancel => {}
            Answer::Submit => {
                let values = form.values();
                let (source, target) = (values[0].trim().to_string(), values[1].trim().to_string());
                self.merge_submit(source, target);
            }
        }
    }

    /// Merge `source` into `target`: the checked-out branch asks first, any other branch moves
    /// without a checkout, and a merge that cannot finish by itself asks what to do.
    fn merge_submit(&mut self, source: String, target: String) {
        if source.is_empty() || target.is_empty() {
            self.show_message("choose the branch to merge and the branch to merge into", true);
            return;
        }
        if source == target {
            self.show_message("cannot merge a branch into itself", true);
            return;
        }
        if target == self.files.branch() {
            self.mode = Mode::Confirm(Confirm::Merge(source));
            return;
        }

        let (fixes, reason) = match self.repo.merge_into(&source, &target) {
            Err(e) => {
                self.show_message(e.to_string(), true);
                return;
            }
            Ok(MergeInto::UpToDate) => {
                self.show_message(format!("{target} already has {source}"), false);
                return;
            }
            Ok(MergeInto::FastForward) => {
                self.show_message(format!("moved {target} forward to {source}"), false);
                self.reload_all();
                return;
            }
            Ok(MergeInto::Merged) => {
                self.show_message(format!("merged {source} into {target}"), false);
                self.reload_all();
                return;
            }
            Ok(MergeInto::Conflicts { files }) => {
                let shown: Vec<&str> = files.iter().take(3).map(String::as_str).collect();
                let more = files.len().saturating_sub(shown.len());
                let more = if more > 0 { format!(" and {more} more") } else { String::new() };
                let reason = format!("conflicts in {}{more}", shown.join(", "));
                (vec![MergeFix::CheckOutHere, MergeFix::NewWorkTree], reason)
            }
            Ok(MergeInto::CheckedOut { path }) => {
                (vec![MergeFix::WorkTreeAt(path)], format!("{target} is checked out elsewhere"))
            }
        };

        let rows = fixes.iter().map(MergeFix::label).collect();
        let choose = Choose::new(&format!("merge {source} into {target}: {reason}"), rows);
        self.mode = Mode::MergeStopped(MergeStop { source, target, fixes }, choose);
    }

    /// A key in the chooser of what to do about a merge that stopped.
    pub(super) fn merge_stopped_key(
        &mut self,
        stop: MergeStop,
        mut choose: Choose,
        key: &KeyEvent,
    ) {
        match choose.key(key) {
            Choice::Open => self.mode = Mode::MergeStopped(stop, choose),
            Choice::Cancel => {}
            Choice::Picked(index) => self.merge_fix(stop, index),
        }
    }

    /// Carry out the fix at `index` of the stopped merge.
    fn merge_fix(&mut self, stop: MergeStop, index: usize) {
        let MergeStop { source, target, fixes } = stop;
        let Some(fix) = fixes.get(index).cloned() else { return };

        match fix {
            MergeFix::CheckOutHere => {
                let done = format!("merged {source} into {target}");
                self.run(done, move |r| {
                    r.checkout_ref(&target, RefKind::Branch)?;
                    r.merge(&source)
                });
            }
            MergeFix::NewWorkTree => {
                let path = self.new_work_tree_path(&target);
                let kind = PromptKind::MergeWorkTree { source, target };
                self.mode = Mode::Prompt(kind, Input::new(path.display().to_string()));
            }
            MergeFix::WorkTreeAt(path) => {
                let done = format!("merged {source} into {target} in {}", path.display());
                self.run(done, move |r| r.merge_in_work_tree(&path, &source));
            }
        }
    }

    /// Where a new work tree for `branch` goes by default: next to this repo's folder, named
    /// after the repo and the branch (`app-feature-x`).
    fn new_work_tree_path(&self, branch: &str) -> PathBuf {
        let root = self.repo.root();
        let repo_name =
            root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let branch_name = branch.replace('/', "-");
        root.with_file_name(format!("{repo_name}-{branch_name}"))
    }

    /// The work tree folder was chosen: check the target out there and merge. Conflicts stay in
    /// that folder, and the message says where.
    pub(super) fn merge_work_tree_submit(&mut self, source: String, target: String, value: String) {
        let path = PathBuf::from(value.trim());
        if path.as_os_str().is_empty() {
            self.show_message("the work tree folder is empty", true);
            return;
        }

        let done = format!("merged {source} into {target} in {}", path.display());
        self.run(done, move |r| {
            r.add_work_tree(&path, &target)?;
            r.merge_in_work_tree(&path, &source)
        });
    }
}
