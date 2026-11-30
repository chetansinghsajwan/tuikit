//! `nu`'s commands, per pane.

use ui::keys::Command;

/// Switching panes and quitting. The runner adds movement, the palette and the help.
pub(super) const COMMON: &[Command] = &[
    Command { id: "focus.next", name: "next pane", desc: "focus the next pane", basic: true },
    Command {
        id: "focus.prev",
        name: "previous pane",
        desc: "focus the previous pane",
        basic: true,
    },
    Command { id: "focus.wifi", name: "Wi-Fi pane", desc: "focus the Wi-Fi pane", basic: true },
    Command {
        id: "focus.bluetooth",
        name: "Bluetooth pane",
        desc: "focus the Bluetooth pane",
        basic: true,
    },
    Command { id: "quit", name: "quit", desc: "close nu", basic: true },
];

/// The commands only the Wi-Fi pane has.
pub(super) const WIFI: &[Command] = &[
    Command {
        id: "wifi.connect",
        name: "connect",
        desc: "connect to the network (asks for the password of a new protected one); on the connected network, disconnect",
        basic: false,
    },
    Command {
        id: "wifi.disconnect",
        name: "disconnect",
        desc: "disconnect from the current network",
        basic: false,
    },
    Command {
        id: "wifi.forget",
        name: "forget",
        desc: "delete the saved connection of the network (asks first)",
        basic: false,
    },
    Command { id: "wifi.scan", name: "scan", desc: "ask the radio for a fresh scan", basic: false },
    Command {
        id: "wifi.power",
        name: "toggle Wi-Fi",
        desc: "turn the Wi-Fi radio on or off",
        basic: false,
    },
];

/// The commands only the Bluetooth pane has.
pub(super) const BLUETOOTH: &[Command] = &[
    Command {
        id: "bt.connect",
        name: "connect",
        desc: "connect to the device (pairs and trusts it first if it is new); on a connected device, disconnect",
        basic: false,
    },
    Command {
        id: "bt.disconnect",
        name: "disconnect",
        desc: "disconnect the device",
        basic: false,
    },
    Command {
        id: "bt.remove",
        name: "forget",
        desc: "unpair the device and delete what is known about it (asks first)",
        basic: false,
    },
    Command {
        id: "bt.trust",
        name: "toggle trust",
        desc: "trust the device (it may connect by itself) or stop trusting it",
        basic: false,
    },
    Command {
        id: "bt.scan",
        name: "scan",
        desc: "start or stop looking for devices",
        basic: false,
    },
    Command {
        id: "bt.power",
        name: "toggle Bluetooth",
        desc: "turn the Bluetooth adapter on or off",
        basic: false,
    },
];
