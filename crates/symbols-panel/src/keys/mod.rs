//! The symbol explorer's commands and default keys (see `docs/usage-design.md`).

/// The default keys of the commands.
mod binds;

/// The commands and the names of the leader menus.
mod commands;

pub use commands::{COMMANDS, GROUPS};

/// The commands and their default keys together, as a keymap takes them.
pub fn commands() -> ui::keys::Commands {
    ui::keys::Commands::of(COMMANDS, binds::DEFAULT_BINDINGS)
}

/// The ids of `COMMANDS`, to tell the explorer's own commands from a host's.
pub fn is_own_command(id: &str) -> bool {
    COMMANDS.iter().any(|a| a.id == id)
}

/// Tests for the key table.
#[cfg(test)]
mod tests;
