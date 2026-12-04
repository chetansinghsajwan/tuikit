//! The default keys of the symbols panel's commands.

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
    Binding { id: "tree.collapse", keys: &["h", "left"] },
    Binding { id: "tree.in", keys: &["l", "right"] },
    Binding { id: "item.open", keys: &["enter"] },
    Binding { id: "tree.fold_all", keys: &["leader z c"] },
    Binding { id: "tree.unfold_all", keys: &["leader z o"] },
    Binding { id: "filter.start", keys: &["/", "leader f"] },
    Binding { id: "palette", keys: &["leader space"] },
    Binding { id: "help", keys: &["?"] },
    Binding { id: "quit", keys: &["q", "esc", "ctrl-c"] },
];
