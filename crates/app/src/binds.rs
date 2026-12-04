//! The default keys of the runner's own commands.

use ui::keys::Binding;

/// The default keys of [`TABS`].
pub(super) const TABS: &[Binding] = &[
    Binding { id: "tab.next", keys: &["]", "leader t l"] },
    Binding { id: "tab.prev", keys: &["[", "leader t h"] },
];

/// The default keys of [`DYNAMIC_TABS`].
pub(super) const DYNAMIC_TABS: &[Binding] = &[
    Binding { id: "tab.new", keys: &["leader t n"] },
    Binding { id: "tab.reopen", keys: &["leader t r"] },
    Binding { id: "tab.duplicate", keys: &["leader t d"] },
    Binding { id: "tab.move_left", keys: &["leader t ["] },
    Binding { id: "tab.move_right", keys: &["leader t ]"] },
    Binding { id: "tab.close", keys: &["leader t c"] },
];

/// The default keys of [`RUNNER`].
pub(super) const RUNNER: &[Binding] =
    &[Binding { id: "palette", keys: &["leader space"] }, Binding { id: "help", keys: &["?"] }];

/// The default keys of [`LOGS`](super::commands::LOGS): under `leader L`, because the lower-case
/// letters are the tools' own.
pub(super) const LOGS: &[Binding] = &[
    Binding { id: "log.open", keys: &["leader L o"] },
    Binding { id: "log.level", keys: &["leader L l"] },
];
