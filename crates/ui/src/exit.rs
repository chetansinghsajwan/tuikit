//! The exit codes every tool uses (see `docs/usage-design.md`), so a script can tell how a tool ended
//! without each tool keeping its own numbers.

use std::process::ExitCode;

/// How a tool ended; the number is the exit code of the process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Exit {
    /// A selection was made, or the work is done.
    Done = 0,

    /// The picker was accepted with nothing selected.
    NoMatch = 1,

    /// A usage error or a failure.
    Failed = 2,

    /// The user cancelled; 130 is the shell's code for an interrupt.
    Cancelled = 130,
}

impl From<Exit> for u8 {
    fn from(exit: Exit) -> u8 {
        exit as u8
    }
}

impl From<Exit> for ExitCode {
    fn from(exit: Exit) -> ExitCode {
        ExitCode::from(exit as u8)
    }
}
