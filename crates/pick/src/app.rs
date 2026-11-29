//! The picker as an app of the shared runner, for the tools that run it on the terminal
//! (`pick` itself and the picker-style tools such as `ev`).

use crate::{Action, Picker};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::Event;
use ratatui::layout::Rect;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use ui::app::{App, Host, Request};

/// The picker as an app of the shared runner, which owns the terminal. Every event is the
/// picker's own (it has its own keys), so the runner's keymap stays out of it.
pub struct PickApp {
    picker: Picker,
    /// Set by the background sources when they have news; the tick takes it.
    wake: Arc<AtomicBool>,
    /// How the picker ended.
    result: Action,
}

impl PickApp {
    /// An app for `picker`; `wake` is the flag its notify callback sets.
    pub fn new(picker: Picker, wake: Arc<AtomicBool>) -> Self {
        PickApp { picker, wake, result: Action::Cancel }
    }

    /// How the picker ended: the selection, or a cancel.
    pub fn into_result(self) -> Action {
        self.result
    }
}

impl App for PickApp {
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

    /// The picker has no runner actions.
    fn run_action(&mut self, _id: &'static str, _host: &mut dyn Host) -> Request {
        Request::None
    }

    /// Lets the picker take what the background sources found.
    fn on_tick(&mut self) -> bool {
        self.wake.store(false, Ordering::Relaxed);
        self.picker.tick()
    }
}
