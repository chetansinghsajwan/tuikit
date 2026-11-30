//! The git panel's commands and the names of its leader menus.

use ui::keys::{Command, Group};

/// Every command of the panel with its default keys. One table feeds the keymap, the palette
/// and the help screen, so the three never disagree.
pub const COMMANDS: &[Command] = &[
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
    Command {
        id: "preview.down",
        name: "scroll diff down",
        desc: "scroll the diff down",
        basic: true,
    },
    Command { id: "preview.up", name: "scroll diff up", desc: "scroll the diff up", basic: true },
    Command {
        id: "preview.next_hunk",
        name: "next hunk",
        desc: "scroll the diff to the next hunk",
        basic: true,
    },
    Command {
        id: "preview.prev_hunk",
        name: "previous hunk",
        desc: "scroll the diff to the previous hunk",
        basic: true,
    },
    Command {
        id: "item.open",
        name: "open",
        desc: "open the file in your editor (on a folder: fold or unfold it)",
        basic: true,
    },
    Command {
        id: "change.stage",
        name: "stage or unstage",
        desc: "stage what is not staged yet in the file or folder under the cursor, or unstage it when it is all staged",
        basic: false,
    },
    Command {
        id: "change.unstage",
        name: "unstage",
        desc: "unstage the file or folder under the cursor",
        basic: false,
    },
    Command {
        id: "change.toggle_all",
        name: "stage or unstage all",
        desc: "stage every change, or unstage everything when all of it is staged already",
        basic: false,
    },
    Command {
        id: "change.discard",
        name: "discard",
        desc: "throw away the work-tree changes of the file (asks first)",
        basic: false,
    },
    Command { id: "commit.new", name: "commit", desc: "commit what is staged", basic: false },
    Command {
        id: "commit.amend",
        name: "amend",
        desc: "add what is staged to the last commit, keeping its message",
        basic: false,
    },
    Command {
        id: "view.tree",
        name: "tree or list",
        desc: "show the changed files as a tree of folders or as a flat list",
        basic: false,
    },
    Command { id: "view.refresh", name: "refresh", desc: "reread the repository", basic: false },
    Command {
        id: "palette",
        name: "commands",
        desc: "search every command by name and run it",
        basic: true,
    },
    Command { id: "help", name: "keys", desc: "list every command with its keys", basic: true },
    Command { id: "quit", name: "quit", desc: "close the panel", basic: true },
];

/// Names for the key prefixes (none here: the panel has no multi-key groups).
pub const GROUPS: &[Group] = &[];
