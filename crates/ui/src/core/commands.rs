//! The shared commands: movement along a list and the scroll of a preview.

use crate::keys::Command;

/// The shared movement commands, registered when the app is `Navigable`. The keys follow
/// `docs/usage-design.md`: `ctrl-d` and `ctrl-u` are left to the preview scroll.
pub const NAV_COMMANDS: &[Command] = &[
    Command { id: "nav.up", name: "up", desc: "move the cursor up", basic: true },
    Command { id: "nav.down", name: "down", desc: "move the cursor down", basic: true },
    Command {
        id: "nav.up_step",
        name: "up a step",
        desc: "move the cursor up several rows",
        basic: true,
    },
    Command {
        id: "nav.down_step",
        name: "down a step",
        desc: "move the cursor down several rows",
        basic: true,
    },
    Command { id: "nav.page_up", name: "page up", desc: "move a page up", basic: true },
    Command { id: "nav.page_down", name: "page down", desc: "move a page down", basic: true },
    Command { id: "nav.top", name: "top", desc: "go to the first row", basic: true },
    Command { id: "nav.bottom", name: "bottom", desc: "go to the last row", basic: true },
];

/// The shared preview commands, registered when the screen offers a [`PreviewScroll`](super::PreviewScroll). `preview.up` and
/// `preview.down` scroll half a page (`ctrl-u`, `ctrl-d`); `top` and `bottom` have no default key and
/// are there for the palette and for the user's own bindings.
pub const PREVIEW_COMMANDS: &[Command] = &[
    Command {
        id: "preview.up",
        name: "scroll preview up",
        desc: "scroll the preview up half a page",
        basic: true,
    },
    Command {
        id: "preview.down",
        name: "scroll preview down",
        desc: "scroll the preview down half a page",
        basic: true,
    },
    Command {
        id: "preview.top",
        name: "preview top",
        desc: "scroll the preview to its first line",
        basic: false,
    },
    Command {
        id: "preview.bottom",
        name: "preview bottom",
        desc: "scroll the preview to its last line",
        basic: false,
    },
];
