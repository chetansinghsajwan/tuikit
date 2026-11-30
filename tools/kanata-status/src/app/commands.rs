//! The few commands the screen offers.

use ui::keys::Command;

/// The few keys the screen binds. All are Ctrl chords, and the runner's leader is one too, because
/// kanata passes every key typed here on to the system as well, so a plain key must not do
/// anything by accident.
pub const COMMANDS: &[Command] = &[
    Command { id: "quit", name: "quit", desc: "close kanata-status", basic: true },
    Command {
        id: "layer.next",
        name: "next layer",
        desc: "look at the next layer of the config",
        basic: true,
    },
    Command {
        id: "layer.prev",
        name: "previous layer",
        desc: "look at the previous layer of the config",
        basic: true,
    },
    Command {
        id: "layer.live",
        name: "live layer",
        desc: "follow the layer kanata is on again",
        basic: true,
    },
    Command {
        id: "history.clear",
        name: "clear history",
        desc: "empty the history log",
        basic: true,
    },
];
