//! The default keys of `tb`'s commands.

use ui::keys::Binding;

/// The default keys of [`COMMANDS`].
pub const DEFAULT_BINDINGS: &[Binding] = &[
    Binding { id: "nav.left", keys: &["h", "left"] },
    Binding { id: "nav.right", keys: &["l", "right"] },
    Binding { id: "nav.first_col", keys: &["0"] },
    Binding { id: "nav.last_col", keys: &["$"] },
    Binding { id: "cell.edit", keys: &["enter", "e"] },
    Binding { id: "cell.clear", keys: &["x"] },
    Binding { id: "cell.copy", keys: &["y"] },
    Binding { id: "cell.paste", keys: &["p"] },
    Binding { id: "row.add", keys: &["a"] },
    Binding { id: "row.add_above", keys: &["O"] },
    Binding { id: "row.delete", keys: &["d"] },
    Binding { id: "row.up", keys: &["K"] },
    Binding { id: "row.down", keys: &["J"] },
    Binding { id: "col.add", keys: &["leader c a"] },
    Binding { id: "col.delete", keys: &["leader c d"] },
    Binding { id: "col.left", keys: &["H", "leader c h"] },
    Binding { id: "col.right", keys: &["L", "leader c l"] },
    Binding { id: "sort.asc", keys: &["s"] },
    Binding { id: "sort.desc", keys: &["S"] },
    Binding { id: "view.header", keys: &["leader t h"] },
    Binding { id: "find.start", keys: &["/"] },
    Binding { id: "find.next", keys: &["n"] },
    Binding { id: "find.prev", keys: &["N"] },
    Binding { id: "undo", keys: &["u"] },
    Binding { id: "redo", keys: &["ctrl-r"] },
    Binding { id: "file.save", keys: &["ctrl-s", "leader w"] },
    Binding { id: "quit", keys: &["q", "ctrl-c"] },
];
