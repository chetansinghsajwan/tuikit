//! The problems list's commands and default keys (see `docs/usage-design.md`).

/// The default keys of the commands.
mod binds;

/// The commands.
mod commands;

pub use commands::COMMANDS;

/// The commands and their default keys together, as a keymap takes them.
pub fn commands() -> ui::keys::Commands {
    ui::keys::Commands::of(COMMANDS, binds::DEFAULT_BINDINGS)
}

/// Tests for the key table.
#[cfg(test)]
mod tests;
