//! The problems list's commands.

use ui::keys::Command;

/// Every command of the list. One table feeds the keymap, the palette and the help screen, so the
/// three never disagree.
pub const COMMANDS: &[Command] = &[
    Command { id: "nav.up", name: "up", desc: "move to the problem above", basic: true },
    Command { id: "nav.down", name: "down", desc: "move to the problem below", basic: true },
    Command { id: "nav.up_step", name: "up a step", desc: "move up several problems", basic: true },
    Command {
        id: "nav.down_step",
        name: "down a step",
        desc: "move down several problems",
        basic: true,
    },
    Command { id: "nav.page_up", name: "page up", desc: "move a page up", basic: true },
    Command { id: "nav.page_down", name: "page down", desc: "move a page down", basic: true },
    Command { id: "nav.top", name: "top", desc: "go to the first problem", basic: true },
    Command { id: "nav.bottom", name: "bottom", desc: "go to the last problem", basic: true },
    Command {
        id: "item.open",
        name: "go to",
        desc: "open the file at the problem in the editor",
        basic: true,
    },
    Command {
        id: "view.severity",
        name: "severity filter",
        desc: "cycle the list: everything, errors and warnings, errors only",
        basic: true,
    },
    Command {
        id: "palette",
        name: "commands",
        desc: "search every command by name and run it",
        basic: true,
    },
    Command { id: "help", name: "keys", desc: "list every command with its keys", basic: true },
    Command { id: "quit", name: "back", desc: "give the keyboard back to the editor", basic: true },
];
