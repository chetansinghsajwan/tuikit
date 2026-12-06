//! The default keys of the file browser's commands.

use keymap::Binding;

/// The default keys of [`NAV`](super::commands::NAV).
pub(super) const NAV: &[Binding] = &[
    Binding { id: "nav.up", keys: &["k", "up", "ctrl-p"] },
    Binding { id: "nav.down", keys: &["j", "down", "ctrl-n"] },
    Binding { id: "nav.up_step", keys: &["ctrl-k"] },
    Binding { id: "nav.down_step", keys: &["ctrl-j"] },
    Binding { id: "nav.page_up", keys: &["pageup"] },
    Binding { id: "nav.page_down", keys: &["pagedown"] },
    Binding { id: "nav.top", keys: &["g", "home"] },
    Binding { id: "nav.bottom", keys: &["G", "end"] },
    Binding { id: "tree.collapse", keys: &["h", "left"] },
];

/// The default keys of [`ITEM`](super::commands::ITEM).
pub(super) const ITEM: &[Binding] = &[
    Binding { id: "item.open", keys: &["enter", "l", "right"] },
    Binding { id: "item.mark", keys: &["tab"] },
    Binding { id: "item.create", keys: &["a", "leader n"] },
    Binding { id: "item.rename", keys: &["r", "leader r"] },
    Binding { id: "item.delete", keys: &["d", "leader d"] },
    Binding { id: "item.delete_forever", keys: &["D"] },
    Binding { id: "item.copy", keys: &["y", "leader y"] },
    Binding { id: "item.cut", keys: &["x", "leader x"] },
    Binding { id: "item.paste", keys: &["p", "leader p"] },
    Binding { id: "item.open_with", keys: &["leader o"] },
    Binding { id: "item.bulk_rename", keys: &["leader B"] },
];

/// The default keys of [`SEARCH`](super::commands::SEARCH).
pub(super) const SEARCH: &[Binding] = &[
    Binding { id: "search.here", keys: &["/"] },
    Binding { id: "search.files", keys: &["leader f"] },
    Binding { id: "search.grep", keys: &["leader s"] },
];

/// The default keys of [`VIEW`](super::commands::VIEW).
pub(super) const VIEW: &[Binding] = &[
    Binding { id: "view.show_hidden", keys: &[".", "leader v h"] },
    Binding { id: "view.show_ignored", keys: &["I", "leader v I"] },
    Binding { id: "view.columns", keys: &["leader v c"] },
    Binding { id: "view.refresh", keys: &["R", "leader v r"] },
    Binding { id: "view.tables_as_text", keys: &["leader v t"] },
];

/// The default keys of [`ROOT`](super::commands::ROOT).
pub(super) const ROOT: &[Binding] = &[
    Binding { id: "root.into", keys: &["leader c l"] },
    Binding { id: "root.focus", keys: &["leader c f"] },
    Binding { id: "root.up", keys: &["leader c h"] },
];

/// The default keys of [`BOOKMARK`](super::commands::BOOKMARK).
pub(super) const BOOKMARK: &[Binding] = &[
    Binding { id: "bookmark.set", keys: &["leader b s"] },
    Binding { id: "bookmark.jump", keys: &["leader b j"] },
    Binding { id: "bookmark.delete", keys: &["leader b d"] },
];

/// The default keys of [`GENERAL`](super::GENERAL).
pub(super) const GENERAL: &[Binding] = &[
    Binding { id: "palette", keys: &["leader space"] },
    Binding { id: "help", keys: &["?"] },
    Binding { id: "back", keys: &["esc"] },
    Binding { id: "quit", keys: &["q", "ctrl-c", "leader q"] },
];
