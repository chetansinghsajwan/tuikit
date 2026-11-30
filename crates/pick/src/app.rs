//! The picker as an app of the shared runner, for the tools that run it on the terminal
//! (`pick` itself and the picker-style tools such as `ev`).

use crate::{Action, Picker};
use app::{App, Host, Request};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::Event;
use ratatui::layout::Rect;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// What a picker tool adds to the shared `PickApp`: how it sets its picker up and what it does
/// when the picker ends. `pick`, `ev` and `cb` each implement it.
pub trait PickTool: Sized {
    /// What the tool starts from: its command line.
    type Args;

    /// Builds the picker and the tool's own state. `notify` is the callback the picker's
    /// background sources call when they have news, so the loop wakes.
    fn init(args: Self::Args, notify: Arc<dyn Fn() + Send + Sync>) -> io::Result<(Picker, Self)>;

    /// Called once the picker ended and the terminal is back: print the selection and return the
    /// exit code.
    fn finish(self, result: Action) -> io::Result<u8>;
}

/// The picker as an app of the shared runner, which owns the terminal. Every event is the
/// picker's own (it has its own keys), so the runner's keymap stays out of it.
pub struct PickApp<T: PickTool> {
    picker: Picker,

    /// Set by the background sources when they have news; the tick takes it.
    wake: Arc<AtomicBool>,

    /// How the picker ended.
    result: Action,

    /// The tool the picker runs for.
    tool: T,
}

impl<T: PickTool> App for PickApp<T> {
    type Args = T::Args;
    type Error = io::Error;

    /// Lets the tool build the picker, and wires its notify callback to the loop.
    fn init(args: T::Args) -> io::Result<Self> {
        let wake = Arc::new(AtomicBool::new(true));
        let notify = {
            let wake = wake.clone();
            Arc::new(move || wake.store(true, Ordering::Relaxed)) as Arc<dyn Fn() + Send + Sync>
        };
        let (picker, tool) = T::init(args, notify)?;
        Ok(PickApp { picker, wake, result: Action::Cancel, tool })
    }

    /// Pickers poll fast, so the list follows its background sources.
    fn tick_interval(&self) -> Duration {
        Duration::from_millis(30)
    }

    /// Hands how the picker ended to the tool.
    fn finish(self) -> io::Result<u8> {
        self.tool.finish(self.result)
    }

    /// Draws the picker.
    fn render(&mut self, cx: &ui::Context, area: Rect, buf: &mut Buffer) {
        self.picker.render(area, buf, cx);
    }

    /// The picker takes every event.
    fn captures_input(&self, _ev: &Event) -> bool {
        true
    }

    /// Feeds a key to the picker and quits once it accepts or cancels.
    fn on_event(&mut self, ev: &Event, _host: &mut dyn Host) -> Request {
        if let Event::Key(_) = ev {
            match self.picker.handle_event(ev) {
                Action::None => {}
                done => {
                    self.result = done;
                    return Request::Quit;
                }
            }
        }
        Request::None
    }

    /// The picker's preview, for the mouse wheel.
    fn preview_scroll(&mut self) -> Option<&mut ui::scroll::PreviewScroll> {
        Some(self.picker.preview_scroll())
    }

    /// The picker has no runner commands.
    fn run_command(&mut self, _id: &'static str, _host: &mut dyn Host) -> Request {
        Request::None
    }

    /// Lets the picker take what the background sources found.
    fn on_tick(&mut self) -> bool {
        self.wake.store(false, Ordering::Relaxed);
        self.picker.tick()
    }
}
