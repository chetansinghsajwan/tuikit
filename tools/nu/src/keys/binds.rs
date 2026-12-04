//! The default keys of `nu`'s commands.

use ui::keys::Binding;

/// The default keys of [`COMMON`].
pub(super) const COMMON: &[Binding] = &[
    Binding { id: "focus.next", keys: &["tab"] },
    Binding { id: "focus.prev", keys: &["backtab"] },
    Binding { id: "focus.wifi", keys: &["1"] },
    Binding { id: "focus.bluetooth", keys: &["2"] },
    Binding { id: "quit", keys: &["q", "esc", "ctrl-c", "leader q"] },
];

/// The default keys of [`WIFI`].
pub(super) const WIFI: &[Binding] = &[
    Binding { id: "wifi.connect", keys: &["enter", "leader c"] },
    Binding { id: "wifi.disconnect", keys: &["x", "leader x"] },
    Binding { id: "wifi.forget", keys: &["d", "leader d"] },
    Binding { id: "wifi.scan", keys: &["s", "leader s"] },
    Binding { id: "wifi.power", keys: &["leader p"] },
];

/// The default keys of [`BLUETOOTH`].
pub(super) const BLUETOOTH: &[Binding] = &[
    Binding { id: "bt.connect", keys: &["enter", "leader c"] },
    Binding { id: "bt.disconnect", keys: &["x", "leader x"] },
    Binding { id: "bt.remove", keys: &["d", "leader d"] },
    Binding { id: "bt.trust", keys: &["t", "leader t"] },
    Binding { id: "bt.scan", keys: &["s", "leader s"] },
    Binding { id: "bt.power", keys: &["leader p"] },
];
