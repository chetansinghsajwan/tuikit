//! The contracts every tool shares: movement along the rows of a list (the `Navigable` trait, the
//! `nav.*` commands with their default keys, and `run_nav` that carries them out) and the scroll of
//! a preview (`PreviewScroll` and the `preview.*` commands), so the runner and the editor-hosted
//! panels move and scroll the same way.

mod binds;
mod commands;
mod nav;
mod scroll;

pub use binds::{NAV_BINDINGS, PREVIEW_BINDINGS};
pub use commands::{NAV_COMMANDS, PREVIEW_COMMANDS};
pub use nav::{Navigable, run_nav};
pub use scroll::PreviewScroll;
