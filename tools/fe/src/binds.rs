//! The default keys of the standalone explorer's own commands.

use ui::keys::Binding;

/// The default keys of [`COMMANDS`].
pub(crate) const DEFAULT_BINDINGS: &[Binding] =
    &[Binding { id: "view.properties", keys: &["leader v i"] }];
