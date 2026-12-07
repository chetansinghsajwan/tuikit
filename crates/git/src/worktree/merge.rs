//! Merging one branch into another without checking the other out, and the work trees a repo
//! has. A branch that is checked out nowhere needs no work tree to merge: the merged tree is
//! built in the object store and the branch moves to the new commit.

use super::*;

/// A work tree of the repo: where it is and the branch it has checked out (none when detached).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkTree {
    pub path: PathBuf,
    pub branch: Option<String>,
}

/// What merging a branch into another branch did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeInto {
    /// The target already has every commit of the source; nothing changed.
    UpToDate,

    /// The target moved forward to the source.
    FastForward,

    /// A merge commit was made on the target.
    Merged,

    /// The two branches change the same lines; nothing changed.
    Conflicts { files: Vec<String> },

    /// The target is checked out in the work tree at `path`, which must do the merge itself.
    CheckedOut { path: PathBuf },
}

impl Repo {
    /// Every work tree of the repo, the main one first.
    pub fn work_trees(&self) -> Result<Vec<WorkTree>, Error> {
        let out = self.git(&["worktree", "list", "--porcelain"], &[])?;

        let mut trees: Vec<WorkTree> = Vec::new();
        for line in out.lines() {
            if let Some(path) = line.strip_prefix("worktree ") {
                trees.push(WorkTree { path: PathBuf::from(path), branch: None });
            } else if let Some(name) = line.strip_prefix("branch refs/heads/")
                && let Some(tree) = trees.last_mut()
            {
                tree.branch = Some(name.to_string());
            }
        }
        Ok(trees)
    }

    /// Check `branch` out in a new work tree at `path` (relative paths start at this work tree).
    pub fn add_work_tree(&self, path: &Path, branch: &str) -> Result<(), Error> {
        let path = path.to_string_lossy();
        self.git(&["worktree", "add", &path, branch], &[]).map(|_| ())
    }

    /// Merge `source` into the local branch `target`, whether or not `target` is checked out.
    /// A branch checked out somewhere is not touched: the answer names its work tree instead.
    /// Conflicts change nothing, so there is no half-merged state to clean up.
    pub fn merge_into(&self, source: &str, target: &str) -> Result<MergeInto, Error> {
        if source == target {
            return Err(Error("a branch cannot merge into itself".into()));
        }
        if source.starts_with('-') || target.starts_with('-') {
            return Err(Error("a branch name cannot start with \"-\"".into()));
        }

        let checked_out =
            self.work_trees()?.into_iter().find(|t| t.branch.as_deref() == Some(target));
        if let Some(tree) = checked_out {
            return Ok(MergeInto::CheckedOut { path: tree.path });
        }

        let target_ref = format!("refs/heads/{target}");
        let target_oid = self
            .git(&["rev-parse", "--verify", "--quiet", &format!("{target_ref}^{{commit}}")], &[])
            .map(|oid| oid.trim().to_string())
            .map_err(|_| Error(format!("no local branch {target}")))?;
        let source_oid = self
            .git(&["rev-parse", "--verify", "--quiet", &format!("{source}^{{commit}}")], &[])
            .map(|oid| oid.trim().to_string())
            .map_err(|_| Error(format!("no branch {source}")))?;

        let base = self.git(&["merge-base", &target_oid, &source_oid], &[])?.trim().to_string();
        if base == source_oid {
            return Ok(MergeInto::UpToDate);
        }
        if base == target_oid {
            self.move_branch(
                &target_ref,
                &source_oid,
                &target_oid,
                &format!("merge {source}: fast-forward"),
            )?;
            return Ok(MergeInto::FastForward);
        }

        // `merge-tree` exits 1 when the merge conflicts: then its output is the tree followed by
        // the conflicted files, one per line.
        let out = self.git_output(&[
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            &target_oid,
            &source_oid,
        ])?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut lines = stdout.lines();
        match out.status.code() {
            Some(0) => {}
            Some(1) => {
                let files = lines.skip(1).map(str::to_string).collect();
                return Ok(MergeInto::Conflicts { files });
            }
            _ => {
                let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
                return Err(Error(
                    msg.lines().last().unwrap_or("git merge-tree failed").to_string(),
                ));
            }
        }
        let tree = lines.next().unwrap_or_default().to_string();

        let message = format!("Merge {source} into {target}");
        let merge_oid = self
            .git(
                &["commit-tree", &tree, "-p", &target_oid, "-p", &source_oid, "-m", &message],
                &[],
            )?
            .trim()
            .to_string();
        self.move_branch(&target_ref, &merge_oid, &target_oid, &format!("merge {source}"))?;
        Ok(MergeInto::Merged)
    }

    /// Merge `source` inside the work tree at `path`, which has the target checked out. A merge
    /// that conflicts stops there, and the error says where to go to resolve it.
    pub fn merge_in_work_tree(&self, path: &Path, source: &str) -> Result<(), Error> {
        let tree = Repo::discover(path)
            .ok_or_else(|| Error(format!("{} is not a work tree", path.display())))?;
        tree.merge(source).map_err(|e| Error(format!("{e}: resolve it in {}", path.display())))
    }

    /// Point `reference` at `new`, only if it still points at `old`, so a branch that moved in
    /// the meantime is not overwritten.
    fn move_branch(
        &self,
        reference: &str,
        new: &str,
        old: &str,
        reason: &str,
    ) -> Result<(), Error> {
        self.git(&["update-ref", "-m", reason, reference, new, old], &[]).map(|_| ())
    }
}
