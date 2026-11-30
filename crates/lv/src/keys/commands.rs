//! The viewer's commands and the names of its leader menus.

use ui::keys::{Command, Group};

/// Every command of the viewer. One table feeds the keymap, the palette and the help screen, so the
/// three never disagree.
pub const COMMANDS: &[Command] = &[
    Command {
        id: "search.start",
        name: "search",
        desc: "type text to look for; the cursor jumps to the first line that has it",
        basic: true,
    },
    Command {
        id: "search.next",
        name: "next match",
        desc: "jump to the next line that has the searched text",
        basic: true,
    },
    Command {
        id: "search.prev",
        name: "previous match",
        desc: "jump to the previous line that has the searched text",
        basic: true,
    },
    Command {
        id: "search.clear",
        name: "clear search",
        desc: "forget the searched text and stop marking it",
        basic: false,
    },
    Command {
        id: "level.next",
        name: "next level filter",
        desc: "show only lines at or above the next level: debug, info, warn, error, then all",
        basic: true,
    },
    Command {
        id: "level.all",
        name: "show all levels",
        desc: "show every line again, whatever its level",
        basic: false,
    },
    Command {
        id: "follow.toggle",
        name: "follow",
        desc: "keep the cursor on the newest line as the log grows (moving up stops it)",
        basic: true,
    },
    Command { id: "quit", name: "quit", desc: "close the viewer", basic: true },
];

/// Names for the key prefixes, shown when a prefix is pending.
pub const GROUPS: &[Group] =
    &[Group { prefix: "leader s", name: "search" }, Group { prefix: "leader v", name: "view" }];
