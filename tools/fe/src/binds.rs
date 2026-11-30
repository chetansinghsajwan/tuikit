//! The default keys of the standalone explorer's own commands.

use ui::keys::DefaultBinding;

/// The default keys of [`COMMANDS`].
pub(crate) const DEFAULT_BINDINGS: &[DefaultBinding] =
    &[DefaultBinding { id: "view.properties", keys: &["leader v i"] }];
