//! The viewer's commands and the names of its leader menus.

use keymap::{Command, Group};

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
    Command {
        id: "time.toggle",
        name: "show time",
        desc: "show or hide the time column",
        basic: false,
    },
    Command {
        id: "relative.toggle",
        name: "show relative time",
        desc: "show or hide the relative time column, next to the time",
        basic: false,
    },
    Command {
        id: "relative.now",
        name: "relative to now",
        desc: "count each log's age from now (5m ago)",
        basic: false,
    },
    Command {
        id: "relative.previous",
        name: "relative to the previous log",
        desc: "count the gap to the log shown above (+120ms)",
        basic: false,
    },
    Command {
        id: "relative.at",
        name: "relative to a time",
        desc: "type a time, and count each log's distance from it (+3.2s, -1m)",
        basic: false,
    },
    Command {
        id: "zone.set",
        name: "time zone",
        desc: "type the zone times are shown in: local, utc, +05:30 or a name like Asia/Kolkata",
        basic: false,
    },
    Command { id: "quit", name: "quit", desc: "close the viewer", basic: true },
];

/// Names for the key prefixes, shown when a prefix is pending.
pub const GROUPS: &[Group] = &[
    Group { prefix: "leader s", name: "search" },
    Group { prefix: "leader v", name: "view" },
    Group { prefix: "leader v r", name: "relative time" },
];
