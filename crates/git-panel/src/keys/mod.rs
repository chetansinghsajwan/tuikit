//! The git panel's commands and default keys (see `docs/usage-design.md`).

/// The default keys of the commands.
mod binds;

/// The commands and the names of the leader menus.
mod commands;

pub use commands::{COMMANDS, GROUPS};

/// The commands and their default keys together, as a keymap takes them.
pub fn commands() -> ui::keys::Commands {
    ui::keys::Commands::of(COMMANDS, binds::DEFAULT_BINDINGS)
}

/// The commands for a host that owns the keymap (the shared app runner): all of `commands()`
/// except the movement, the preview scroll, the palette and the help, which the shell registers itself.
pub fn hosted_commands() -> ui::keys::Commands {
    let shell_owned = |id: &str| {
        id.starts_with("nav.") || matches!(id, "palette" | "help" | "preview.up" | "preview.down")
    };
    let all = commands();
    ui::keys::Commands {
        commands: all.commands.into_iter().filter(|a| !shell_owned(a.id)).collect(),
        default_bindings: all.default_bindings.into_iter().filter(|b| !shell_owned(b.id)).collect(),
    }
}

/// The ids of `COMMANDS`, to tell the panel's own commands from a host's.
pub fn is_own_command(id: &str) -> bool {
    COMMANDS.iter().any(|a| a.id == id)
}
