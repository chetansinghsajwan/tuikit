//! The default keys of `gu`'s commands.

use ui::keys::Binding;

/// The default keys of [`GLOBAL`].
pub(super) const GLOBAL: &[Binding] = &[
    Binding { id: "focus.next", keys: &["tab"] },
    Binding { id: "focus.prev", keys: &["backtab"] },
    Binding { id: "focus.files", keys: &["1"] },
    Binding { id: "focus.branches", keys: &["3"] },
    Binding { id: "focus.commits", keys: &["2"] },
    Binding { id: "focus.stashes", keys: &["4"] },
    Binding { id: "focus.submodules", keys: &["5"] },
    Binding { id: "repo.up", keys: &["leader U"] },
    Binding { id: "remote.fetch", keys: &["leader r f"] },
    Binding { id: "remote.pull", keys: &["leader r p"] },
    Binding { id: "remote.push", keys: &["leader r P"] },
    Binding { id: "remote.force_push", keys: &["leader r F"] },
    Binding { id: "switch.to", keys: &["leader S"] },
    Binding { id: "op.continue", keys: &["leader o c"] },
    Binding { id: "op.abort", keys: &["leader o a"] },
];

/// The default keys of [`COMMON`].
pub(super) const COMMON: &[Binding] = &[
    Binding { id: "preview.next_hunk", keys: &["}"] },
    Binding { id: "preview.prev_hunk", keys: &["{"] },
    Binding { id: "preview.next_file", keys: &[")"] },
    Binding { id: "preview.prev_file", keys: &["("] },
    Binding { id: "preview.fold", keys: &["z"] },
    Binding { id: "preview.whitespace", keys: &["w"] },
    Binding { id: "back", keys: &["esc"] },
    Binding { id: "quit", keys: &["q", "ctrl-c", "leader q"] },
];

/// The default keys of [`COMMIT_FILES`].
pub(super) const COMMIT_FILES: &[Binding] = &[
    Binding { id: "tree.in", keys: &["enter", "l", "right"] },
    Binding { id: "tree.collapse", keys: &["h", "left"] },
];

/// The default keys of [`COMMON`] while the files of a commit show: `q` and backspace go back to
/// the commits instead of quitting.
pub(super) const COMMIT_FILES_COMMON: &[Binding] = &[
    Binding { id: "preview.next_hunk", keys: &["}"] },
    Binding { id: "preview.prev_hunk", keys: &["{"] },
    Binding { id: "preview.next_file", keys: &[")"] },
    Binding { id: "preview.prev_file", keys: &["("] },
    Binding { id: "preview.fold", keys: &["z"] },
    Binding { id: "preview.whitespace", keys: &["w"] },
    Binding { id: "back", keys: &["esc", "q", "backspace"] },
    Binding { id: "quit", keys: &["ctrl-c", "leader q"] },
];

/// The default keys of [`BRANCHES`].
pub(super) const BRANCHES: &[Binding] = &[
    Binding { id: "branch.checkout", keys: &["enter", "leader k"] },
    Binding { id: "branch.new", keys: &["n", "leader n"] },
    Binding { id: "branch.delete", keys: &["d", "leader d"] },
    Binding { id: "branch.force_delete", keys: &["D"] },
    Binding { id: "branch.merge", keys: &["M", "leader m"] },
    Binding { id: "branch.rebase", keys: &["B", "leader b"] },
    Binding { id: "branch.rename", keys: &["r", "leader e"] },
];

/// The default keys of [`COMMITS`].
pub(super) const COMMITS: &[Binding] = &[
    Binding { id: "commit.files", keys: &["l", "right", "leader l"] },
    Binding { id: "commit.copy_hash", keys: &["y", "leader y"] },
    Binding { id: "commit.checkout", keys: &["enter", "leader k"] },
    Binding { id: "search.start", keys: &["/", "leader s"] },
    Binding { id: "search.next", keys: &["n"] },
    Binding { id: "search.prev", keys: &["N"] },
    Binding { id: "filter.open", keys: &["f", "leader f"] },
    Binding { id: "filter.clear", keys: &["F", "leader F"] },
    Binding { id: "view.graph", keys: &["v g"] },
    Binding { id: "view.hash", keys: &["v h"] },
    Binding { id: "view.author", keys: &["v a"] },
    Binding { id: "view.author_name", keys: &["v n"] },
    Binding { id: "view.refs", keys: &["v r"] },
    Binding { id: "view.subject", keys: &["v m"] },
    Binding { id: "view.rel_time", keys: &["v t"] },
    Binding { id: "view.abs_time", keys: &["v d"] },
    Binding { id: "view.all", keys: &["v b"] },
    Binding { id: "view.detail", keys: &["v p", "p"] },
    Binding { id: "commit.compare_work", keys: &["M"] },
    Binding { id: "commit.compare", keys: &["m"] },
    Binding { id: "commit.cherry_pick", keys: &["C", "leader c"] },
    Binding { id: "commit.revert", keys: &["R", "leader v"] },
    Binding { id: "commit.amend", keys: &["A", "leader A"] },
    Binding { id: "commit.reword", keys: &["r", "leader w"] },
    Binding { id: "commit.branch", keys: &["b", "leader n"] },
    Binding { id: "commit.tag", keys: &["t", "leader t"] },
    Binding { id: "commit.reset_soft", keys: &["leader z s"] },
    Binding { id: "commit.reset_mixed", keys: &["leader z m"] },
    Binding { id: "commit.reset_hard", keys: &["leader z h"] },
];

/// The default keys of [`STASHES`].
pub(super) const STASHES: &[Binding] = &[
    Binding { id: "stash.new", keys: &["n", "leader n"] },
    Binding { id: "stash.apply", keys: &["a", "enter", "leader a"] },
    Binding { id: "stash.pop", keys: &["p", "leader p"] },
    Binding { id: "stash.drop", keys: &["d", "leader d"] },
];

/// The default keys of [`SUBMODULES`].
pub(super) const SUBMODULES: &[Binding] = &[
    Binding { id: "submodule.open", keys: &["enter", "l", "right", "leader k"] },
    Binding { id: "submodule.update", keys: &["u", "leader a"] },
    Binding { id: "submodule.update_all", keys: &["U"] },
    Binding { id: "submodule.update_remote", keys: &["r", "leader p"] },
    Binding { id: "submodule.sync", keys: &["s"] },
    Binding { id: "submodule.add", keys: &["n", "a", "leader n"] },
    Binding { id: "submodule.remove", keys: &["d", "leader d"] },
];
