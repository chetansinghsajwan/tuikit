//! The default keys of the problems list's commands.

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
    Binding { id: "item.open", keys: &["enter", "l", "right"] },
    Binding { id: "view.severity", keys: &["f"] },
    Binding { id: "palette", keys: &["leader space"] },
    Binding { id: "help", keys: &["?"] },
    Binding { id: "quit", keys: &["q", "esc", "ctrl-c"] },
];
