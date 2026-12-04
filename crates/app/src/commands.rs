//! The runner's own commands: tabs, the palette and the help.

use ui::keys::{Command, Group};

/// The tab commands of every app with tabs.
pub(super) const TABS: &[Command] = &[
    Command { id: "tab.next", name: "next tab", desc: "switch to the next tab", basic: true },
    Command {
        id: "tab.prev",
        name: "previous tab",
        desc: "switch to the previous tab",
        basic: true,
    },
];

/// The extra tab commands of an app whose tabs the user opens and closes.
pub(super) const DYNAMIC_TABS: &[Command] = &[
    Command {
        id: "tab.new",
        name: "new tab",
        desc: "open a new tab in the same place",
        basic: false,
    },
    Command {
        id: "tab.reopen",
        name: "reopen tab",
        desc: "bring back the tab closed last",
        basic: false,
    },
    Command {
        id: "tab.duplicate",
        name: "duplicate tab",
        desc: "open a copy of this tab next to it",
        basic: false,
    },
    Command {
        id: "tab.move_left",
        name: "move tab left",
        desc: "move this tab one place left",
        basic: false,
    },
    Command {
        id: "tab.move_right",
        name: "move tab right",
        desc: "move this tab one place right",
        basic: false,
    },
    Command { id: "tab.close", name: "close tab", desc: "close this tab", basic: false },
];

/// The commands of the runner itself, on every app.
pub(super) const RUNNER: &[Command] = &[
    Command {
        id: "palette",
        name: "commands",
        desc: "search every command by name and run it",
        basic: true,
    },
    Command { id: "help", name: "keys", desc: "list every command with its keys", basic: true },
];

/// The name of the leader menu behind `leader t`.
pub(super) const TAB_GROUP: Group = Group { prefix: "leader t", name: "tabs" };

/// The commands on the log every tool keeps, on every app.
pub(super) const LOGS: &[Command] = &[
    Command {
        id: "log.open",
        name: "open the log",
        desc: "show what this tool wrote to its log, in the log viewer",
        basic: false,
    },
    Command {
        id: "log.level",
        name: "change the log level",
        desc: "write more to the log: error, warn, info, debug, trace, then error again",
        basic: false,
    },
];

/// The name of the leader menu behind `leader L`.
pub(super) const LOG_GROUP: Group = Group { prefix: "leader L", name: "logs" };
