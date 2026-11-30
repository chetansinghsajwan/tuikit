//! The standalone explorer's own commands.

use ui::keys::Command;

/// The standalone app's own commands, registered next to the panel's. The tabs come from the runner.
pub(crate) const COMMANDS: &[Command] = &[Command {
    id: "view.properties",
    name: "properties",
    desc: "show or hide the properties pane",
    basic: false,
}];
