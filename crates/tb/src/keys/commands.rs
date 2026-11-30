//! The table editor's commands and the names of its leader menus.

use ui::keys::{Command, Group};

/// Every command of the editor with its default keys. One table feeds the keymap, the palette
/// and the help screen, so the three never disagree.
pub const COMMANDS: &[Command] = &[
    Command { id: "nav.left", name: "left", desc: "move to the cell on the left", basic: true },
    Command { id: "nav.right", name: "right", desc: "move to the cell on the right", basic: true },
    Command {
        id: "nav.first_col",
        name: "first column",
        desc: "go to the first column",
        basic: true,
    },
    Command { id: "nav.last_col", name: "last column", desc: "go to the last column", basic: true },
    Command { id: "cell.edit", name: "edit cell", desc: "edit the text of the cell", basic: false },
    Command { id: "cell.clear", name: "clear cell", desc: "empty the cell", basic: false },
    Command { id: "cell.copy", name: "copy cell", desc: "copy the text of the cell", basic: false },
    Command {
        id: "cell.paste",
        name: "paste",
        desc: "put the last copied text in the cell",
        basic: false,
    },
    Command { id: "row.add", name: "add row", desc: "add an empty row below", basic: false },
    Command {
        id: "row.add_above",
        name: "add row above",
        desc: "add an empty row above",
        basic: false,
    },
    Command {
        id: "row.delete",
        name: "delete row",
        desc: "delete the row (asks, `d` again confirms)",
        basic: false,
    },
    Command { id: "row.up", name: "move row up", desc: "move the row one up", basic: false },
    Command { id: "row.down", name: "move row down", desc: "move the row one down", basic: false },
    Command {
        id: "col.add",
        name: "add column",
        desc: "add an empty column after this one",
        basic: false,
    },
    Command {
        id: "col.delete",
        name: "delete column",
        desc: "delete the column (asks)",
        basic: false,
    },
    Command {
        id: "col.left",
        name: "move column left",
        desc: "move the column one left",
        basic: false,
    },
    Command {
        id: "col.right",
        name: "move column right",
        desc: "move the column one right",
        basic: false,
    },
    Command {
        id: "sort.asc",
        name: "sort ascending",
        desc: "sort the rows by this column (numbers as numbers)",
        basic: false,
    },
    Command {
        id: "sort.desc",
        name: "sort descending",
        desc: "sort the rows by this column, largest first",
        basic: false,
    },
    Command {
        id: "view.header",
        name: "toggle header",
        desc: "the first row is a header: it stays on top and is not sorted",
        basic: false,
    },
    Command {
        id: "find.start",
        name: "find",
        desc: "jump to the next cell containing the text",
        basic: false,
    },
    Command { id: "find.next", name: "next match", desc: "jump to the next match", basic: false },
    Command {
        id: "find.prev",
        name: "previous match",
        desc: "jump to the previous match",
        basic: false,
    },
    Command { id: "undo", name: "undo", desc: "undo the last change", basic: false },
    Command { id: "redo", name: "redo", desc: "redo the change undone", basic: false },
    Command { id: "file.save", name: "save", desc: "write the table to its file", basic: false },
    Command {
        id: "quit",
        name: "quit",
        desc: "close the editor (asks when there are unsaved changes)",
        basic: true,
    },
];

/// Names for the key prefixes, shown when a prefix is pending.
pub const GROUPS: &[Group] =
    &[Group { prefix: "leader c", name: "column" }, Group { prefix: "leader t", name: "table" }];
