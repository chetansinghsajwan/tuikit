//! The default keys of the viewer's commands.

use keymap::Binding;

/// The default keys of [`COMMANDS`](super::COMMANDS).
pub const DEFAULT_BINDINGS: &[Binding] = &[
    Binding { id: "search.start", keys: &["/", "leader s s"] },
    Binding { id: "search.next", keys: &["n", "leader s n"] },
    Binding { id: "search.prev", keys: &["N", "leader s p"] },
    Binding { id: "search.clear", keys: &["esc"] },
    Binding { id: "level.next", keys: &["l", "leader v l"] },
    Binding { id: "level.all", keys: &["L", "leader v a"] },
    Binding { id: "follow.toggle", keys: &["f", "leader v f"] },
    Binding { id: "time.toggle", keys: &["leader v t"] },
    Binding { id: "relative.toggle", keys: &["leader v r r"] },
    Binding { id: "relative.now", keys: &["leader v r n"] },
    Binding { id: "relative.previous", keys: &["leader v r p"] },
    Binding { id: "relative.at", keys: &["leader v r t"] },
    Binding { id: "zone.set", keys: &["leader v z"] },
    Binding { id: "quit", keys: &["q", "ctrl-c"] },
];
