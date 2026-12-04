//! The default keys of the shared commands.

use crate::keys::Binding;

/// The default keys of [`NAV_COMMANDS`](super::NAV_COMMANDS).
pub const NAV_BINDINGS: &[Binding] = &[
    Binding { id: "nav.up", keys: &["k", "up", "ctrl-p"] },
    Binding { id: "nav.down", keys: &["j", "down", "ctrl-n"] },
    Binding { id: "nav.up_step", keys: &["ctrl-k"] },
    Binding { id: "nav.down_step", keys: &["ctrl-j"] },
    Binding { id: "nav.page_up", keys: &["pageup"] },
    Binding { id: "nav.page_down", keys: &["pagedown"] },
    Binding { id: "nav.top", keys: &["g", "home"] },
    Binding { id: "nav.bottom", keys: &["G", "end"] },
];

/// The default keys of [`PREVIEW_COMMANDS`](super::PREVIEW_COMMANDS).
pub const PREVIEW_BINDINGS: &[Binding] = &[
    Binding { id: "preview.up", keys: &["ctrl-u"] },
    Binding { id: "preview.down", keys: &["ctrl-d"] },
];
