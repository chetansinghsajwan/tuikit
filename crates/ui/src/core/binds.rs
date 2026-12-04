//! The default keys of the shared commands.

use crate::keys::DefaultBinding;

/// The default keys of [`NAV_COMMANDS`].
pub const NAV_BINDINGS: &[DefaultBinding] = &[
    DefaultBinding { id: "nav.up", keys: &["k", "up", "ctrl-p"] },
    DefaultBinding { id: "nav.down", keys: &["j", "down", "ctrl-n"] },
    DefaultBinding { id: "nav.up_step", keys: &["ctrl-k"] },
    DefaultBinding { id: "nav.down_step", keys: &["ctrl-j"] },
    DefaultBinding { id: "nav.page_up", keys: &["pageup"] },
    DefaultBinding { id: "nav.page_down", keys: &["pagedown"] },
    DefaultBinding { id: "nav.top", keys: &["g", "home"] },
    DefaultBinding { id: "nav.bottom", keys: &["G", "end"] },
];

/// The default keys of [`PREVIEW_COMMANDS`].
pub const PREVIEW_BINDINGS: &[DefaultBinding] = &[
    DefaultBinding { id: "preview.up", keys: &["ctrl-u"] },
    DefaultBinding { id: "preview.down", keys: &["ctrl-d"] },
];
