//! The commands of every domain of the file browser, in the order the help lists them.

use keymap::Command;

/// The commands of movement and folding.
pub(super) const NAV: &[Command] = &[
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
        id: "tree.collapse",
        name: "collapse",
        desc: "collapse the folder, or go to the parent folder's row",
        basic: true,
    },
];

/// The commands that act on the row under the cursor or the marked rows.
pub(super) const ITEM: &[Command] = &[
    Command {
        id: "item.open",
        name: "open",
        desc: "open the file, or expand the folder",
        basic: true,
    },
    Command {
        id: "item.mark",
        name: "mark",
        desc: "mark or unmark the row for a multi-row command",
        basic: true,
    },
    Command {
        id: "item.create",
        name: "new",
        desc: "create a file (a trailing / makes a folder)",
        basic: false,
    },
    Command { id: "item.rename", name: "rename", desc: "rename the row", basic: false },
    Command {
        id: "item.delete",
        name: "delete",
        desc: "move the marked rows to the trash (asks first)",
        basic: false,
    },
    Command {
        id: "item.delete_forever",
        name: "delete forever",
        desc: "delete the marked rows permanently (asks first)",
        basic: false,
    },
    Command { id: "item.copy", name: "copy", desc: "copy the marked rows", basic: false },
    Command { id: "item.cut", name: "cut", desc: "cut the marked rows", basic: false },
    Command {
        id: "item.paste",
        name: "paste",
        desc: "paste into the folder under the cursor",
        basic: false,
    },
    Command {
        id: "item.open_with",
        name: "open with",
        desc: "open the row with a command you type",
        basic: false,
    },
    Command {
        id: "item.bulk_rename",
        name: "bulk rename",
        desc: "rename the marked rows together in your editor",
        basic: false,
    },
];

/// The commands of search.
pub(super) const SEARCH: &[Command] = &[
    Command {
        id: "search.here",
        name: "find here",
        desc: "find names in the folder under the cursor only, not in its subfolders (the picker)",
        basic: false,
    },
    Command {
        id: "search.files",
        name: "find everywhere",
        desc: "find files by name in the root and every subfolder (the picker)",
        basic: false,
    },
    Command {
        id: "search.grep",
        name: "grep",
        desc: "search file contents (the picker)",
        basic: false,
    },
];

/// The commands of what the list shows.
pub(super) const VIEW: &[Command] = &[
    Command {
        id: "view.show_hidden",
        name: "hidden files",
        desc: "show or hide dot files",
        basic: false,
    },
    Command {
        id: "view.show_ignored",
        name: "ignored files",
        desc: "show or hide the entries .gitignore and the other ignore files hide",
        basic: false,
    },
    Command {
        id: "view.columns",
        name: "columns",
        desc: "cycle the columns: permissions, size and time / size and time / permissions and time / off",
        basic: false,
    },
    Command {
        id: "view.refresh",
        name: "refresh",
        desc: "reread the folders and the git status",
        basic: false,
    },
    Command {
        id: "view.tables_as_text",
        name: "tables as text",
        desc: "show CSV, TSV and spreadsheets in the preview as text instead of tables (and back)",
        basic: false,
    },
];

/// The commands of which folder is the root.
pub(super) const ROOT: &[Command] = &[
    Command {
        id: "root.into",
        name: "cd into",
        desc: "make the folder under the cursor the root",
        basic: false,
    },
    Command {
        id: "root.focus",
        name: "focus folder",
        desc: "make the folder the cursor row sits in the root, so only its own entries show",
        basic: false,
    },
    Command { id: "root.up", name: "cd up", desc: "make the parent folder the root", basic: false },
];

/// The commands of bookmarks.
pub(super) const BOOKMARK: &[Command] = &[
    Command {
        id: "bookmark.set",
        name: "save bookmark",
        desc: "save the folder under the cursor under a key you type",
        basic: false,
    },
    Command {
        id: "bookmark.jump",
        name: "go to bookmark",
        desc: "make a bookmarked folder the root",
        basic: false,
    },
    Command {
        id: "bookmark.delete",
        name: "delete bookmark",
        desc: "delete a bookmark",
        basic: false,
    },
];

/// The commands that belong to no domain: the palette, the help, back and quit.
pub(super) const GENERAL: &[Command] = &[
    Command {
        id: "palette",
        name: "commands",
        desc: "search every command by name and run it",
        basic: true,
    },
    Command { id: "help", name: "keys", desc: "list every command with its keys", basic: false },
    Command { id: "back", name: "back", desc: "clear the marks, else close", basic: true },
    Command { id: "quit", name: "quit", desc: "close the explorer", basic: true },
];
