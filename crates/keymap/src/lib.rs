//! The command registry behind every tool's keys (see `docs/usage-design.md`).
//!
//! A tool declares its commands (id, name, description) and, apart from them, the default keys that run them, and feeds key
//! events to a [`Keymap`]; the keymap resolves single keys and sequences such as
//! `leader v c`, and describes what can follow a started sequence ([`Menu`], the
//! which-key popup the toolkit draws). Names and descriptions are what a command palette and
//! the `?` help list.
//!
//! Key names: a character (`j`, `G`, `.`), or `space`, `enter`, `esc`, `tab`,
//! `backtab`, `backspace`, `up`, `down`, `left`, `right`, `home`, `end`, `pageup`,
//! `pagedown`, with `ctrl-` or `alt-` in front. `leader` stands for the configured
//! leader key. A binding is one key or several separated by spaces.

mod chord;
mod commands;
mod keymap;
mod menu;
mod row;

pub use chord::{Chord, pressed};
pub use commands::{Binding, Command, Commands, Group};
pub use keymap::{Feed, Keymap, RebindError};
pub use menu::{MENU_TITLE, Menu, MenuEntry};
pub use row::Row;

#[cfg(test)]
mod tests;
