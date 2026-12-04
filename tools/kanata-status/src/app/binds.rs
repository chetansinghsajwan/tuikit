//! The default keys of the screen's commands.

use ui::keys::Binding;

/// The default keys of [`COMMANDS`].
pub const DEFAULT_BINDINGS: &[Binding] = &[
    Binding { id: "quit", keys: &["ctrl-q"] },
    Binding { id: "layer.next", keys: &["ctrl-n"] },
    Binding { id: "layer.prev", keys: &["ctrl-p"] },
    Binding { id: "layer.live", keys: &["ctrl-l"] },
    Binding { id: "history.clear", keys: &["ctrl-k"] },
];
