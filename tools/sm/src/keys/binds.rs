//! The default keys of the monitor's commands.

use ui::keys::Binding;

/// The default keys of [`COMMANDS`](super::COMMANDS).
pub const DEFAULT_BINDINGS: &[Binding] = &[
    Binding { id: "sort.next", keys: &["s", "leader s n"] },
    Binding { id: "sort.reverse", keys: &["r", "leader s r"] },
    Binding { id: "view.tree", keys: &["t", "leader v t"] },
    Binding { id: "filter.start", keys: &["/", "f"] },
    Binding { id: "filter.clear", keys: &["esc"] },
    Binding { id: "proc.details", keys: &["enter", "i", "leader p i"] },
    Binding { id: "proc.term", keys: &["x", "leader p t"] },
    Binding { id: "proc.kill", keys: &["X", "leader p k"] },
    Binding { id: "panel.cpu", keys: &["leader w c"] },
    Binding { id: "panel.memory", keys: &["leader w m"] },
    Binding { id: "panel.network", keys: &["leader w n"] },
    Binding { id: "panel.processes", keys: &["leader w p"] },
    Binding { id: "panel.sensors", keys: &["leader w s"] },
    Binding { id: "quit", keys: &["q", "ctrl-c"] },
];
