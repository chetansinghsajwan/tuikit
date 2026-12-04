//! The log of the tool: the file it is written to (`logger`), and the shared commands on it, opening
//! it in the log viewer and changing how much the tool writes. Each command returns the message the
//! runner shows at the foot of the screen.

mod logger;

pub(crate) use logger::init;

use crate::{Host, with_overlay};
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::Command;
use ui::components::footer::Notice;

/// The log viewer, a tool of its own: the runner starts it as a program, so the runner does not
/// depend on it.
const VIEWER: &str = "lv";

/// Shows the log in the log viewer, in a popup over the tool inside zellij and over the whole
/// screen elsewhere.
pub(super) fn open(host: &mut dyn Host) -> Notice {
    let Some(path) = logger::path() else {
        return Notice::new("there is no log: it could not be opened at startup", true);
    };

    match with_overlay(host, || show(path)).and_then(|shown| shown) {
        Ok(()) => Notice::new(format!("the log is {}", path.display()), false),
        Err(e) => Notice::new(format!("could not start {VIEWER}: {e}"), true),
    }
}

/// Moves the level of the log one step and says which it is now.
pub(super) fn change_level() -> Notice {
    let level = logger::next_level();

    Notice::new(format!("log level: {}", level.as_str().to_lowercase()), false)
}

/// Runs the viewer on `path` and waits for it to end.
fn show(path: &Path) -> io::Result<()> {
    if crate::floating::wanted(false) {
        let percent = ui::Theme::load().layout.popup_percent;
        let args: [OsString; 1] = [path.as_os_str().to_owned()];

        return crate::floating::run_command(VIEWER, &args, percent);
    }

    let status = Command::new(VIEWER).arg(path).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{VIEWER} exited with {status}")))
    }
}
