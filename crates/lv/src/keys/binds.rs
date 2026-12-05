//! The default keys of the viewer's commands.

use keymap::Binding;

/// The default keys of [`COMMANDS`](super::COMMANDS), and the viewer's own keys for the shared
/// `nav.top` and `nav.bottom`.
pub const DEFAULT_BINDINGS: &[Binding] = &[
    Binding { id: "search.start", keys: &["/", "leader s s"] },
    Binding { id: "search.next", keys: &["n", "leader s n"] },
    Binding { id: "search.prev", keys: &["N", "leader s p"] },
    Binding { id: "search.clear", keys: &["esc"] },
    Binding { id: "level.error", keys: &["l e", "leader v l e"] },
    Binding { id: "level.warn", keys: &["l w", "leader v l w"] },
    Binding { id: "level.info", keys: &["l i", "leader v l i"] },
    Binding { id: "level.debug", keys: &["l d", "leader v l d"] },
    Binding { id: "level.trace", keys: &["l t", "leader v l t"] },
    Binding { id: "level.all", keys: &["l a", "L", "leader v l a"] },
    Binding { id: "go.serial", keys: &["g n"] },
    Binding { id: "go.time", keys: &["g t"] },
    // The shared top and bottom keys, moved under `g` as helix has them.
    Binding { id: "nav.top", keys: &["g g", "home"] },
    Binding { id: "nav.bottom", keys: &["G", "end", "g e"] },
    Binding { id: "follow.toggle", keys: &["f", "leader v f"] },
    Binding { id: "view.preview", keys: &["p", "leader v p"] },
    Binding { id: "time.toggle", keys: &["leader v t"] },
    Binding { id: "relative.toggle", keys: &["leader v r r"] },
    Binding { id: "relative.now", keys: &["leader v r n"] },
    Binding { id: "relative.previous", keys: &["leader v r p"] },
    Binding { id: "relative.at", keys: &["leader v r t"] },
    Binding { id: "zone.set", keys: &["leader v z"] },
    Binding { id: "quit", keys: &["q", "ctrl-c"] },
];
