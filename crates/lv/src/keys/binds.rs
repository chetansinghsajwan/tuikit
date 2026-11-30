//! The default keys of the viewer's commands.

use ui::keys::DefaultBinding;

/// The default keys of [`COMMANDS`](super::COMMANDS).
pub const DEFAULT_BINDINGS: &[DefaultBinding] = &[
    DefaultBinding { id: "search.start", keys: &["/", "leader s s"] },
    DefaultBinding { id: "search.next", keys: &["n", "leader s n"] },
    DefaultBinding { id: "search.prev", keys: &["N", "leader s p"] },
    DefaultBinding { id: "search.clear", keys: &["esc"] },
    DefaultBinding { id: "level.next", keys: &["l", "leader v l"] },
    DefaultBinding { id: "level.all", keys: &["L", "leader v a"] },
    DefaultBinding { id: "follow.toggle", keys: &["f", "leader v f"] },
    DefaultBinding { id: "quit", keys: &["q", "ctrl-c"] },
];
