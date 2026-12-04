//! The default keys of the git panel's commands.

use ui::keys::Binding;

/// The default keys of [`COMMANDS`].
pub const DEFAULT_BINDINGS: &[Binding] = &[
    Binding { id: "nav.up", keys: &["k", "up", "ctrl-p"] },
    Binding { id: "nav.down", keys: &["j", "down", "ctrl-n"] },
    Binding { id: "nav.up_step", keys: &["ctrl-k"] },
    Binding { id: "nav.down_step", keys: &["ctrl-j"] },
    Binding { id: "nav.page_up", keys: &["pageup"] },
    Binding { id: "nav.page_down", keys: &["pagedown"] },
    Binding { id: "nav.top", keys: &["g", "home"] },
    Binding { id: "nav.bottom", keys: &["G", "end"] },
    Binding { id: "preview.down", keys: &["ctrl-d"] },
    Binding { id: "preview.up", keys: &["ctrl-u"] },
    Binding { id: "preview.next_hunk", keys: &["}"] },
    Binding { id: "preview.prev_hunk", keys: &["{"] },
    Binding { id: "item.open", keys: &["enter", "l", "right"] },
    Binding { id: "change.stage", keys: &["s", "leader s"] },
    Binding { id: "change.unstage", keys: &["u", "leader u"] },
    Binding { id: "change.toggle_all", keys: &["a", "leader a"] },
    Binding { id: "change.discard", keys: &["d", "leader d"] },
    Binding { id: "commit.new", keys: &["c", "leader c"] },
    Binding { id: "commit.amend", keys: &["C", "leader C"] },
    Binding { id: "view.tree", keys: &["t", "leader t"] },
    Binding { id: "view.refresh", keys: &["leader R"] },
    Binding { id: "palette", keys: &["leader space"] },
    Binding { id: "help", keys: &["?"] },
    Binding { id: "quit", keys: &["q", "esc", "ctrl-c", "leader q"] },
];
