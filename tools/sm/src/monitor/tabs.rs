//! The tabs of the monitor: the overview with every pane, then one tab per pane that gives it the
//! whole screen.

use super::Monitor;
use app::Tabbed;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// One screen of the monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    /// Every pane shown at once, laid out by the panels the user turned on.
    Overview,
    Cpu,
    Memory,
    Network,
    Sensors,
    Processes,
}

/// The tabs in the order of the strip.
const TABS: [Tab; 6] =
    [Tab::Overview, Tab::Cpu, Tab::Memory, Tab::Network, Tab::Sensors, Tab::Processes];

impl Tab {
    /// The name on the strip.
    fn label(self) -> &'static str {
        match self {
            Tab::Overview => "Overview",
            Tab::Cpu => "CPU",
            Tab::Memory => "Memory",
            Tab::Network => "Network",
            Tab::Sensors => "Sensors",
            Tab::Processes => "Processes",
        }
    }

    /// The place of the tab on the strip (0 for the first).
    fn index(self) -> usize {
        TABS.iter().position(|t| *t == self).unwrap_or(0)
    }

    /// Whether the process list is on this screen, so the keys that work on it apply.
    pub(super) fn shows_processes(self) -> bool {
        matches!(self, Tab::Overview | Tab::Processes)
    }
}

impl Monitor {
    /// Draws the strip of tabs in the first row of `area`.
    pub(super) fn draw_tabs(&self, area: Rect, buf: &mut Buffer, cx: &ui::Context) {
        let labels: Vec<ui::components::tabs::Label> =
            TABS.iter().map(|t| ui::components::tabs::Label::new(t.label())).collect();
        ui::components::tabs::render(area, buf, cx, &labels, self.tab.index(), true);
    }

    /// Draws the screen of the active tab in `body`.
    pub(super) fn draw_tab(&mut self, body: Rect, buf: &mut Buffer, cx: &ui::Context) {
        match self.tab {
            Tab::Overview => self.draw_overview(body, buf, cx),
            Tab::Cpu => self.draw_cpu(body, buf, cx, true),
            Tab::Memory => self.draw_memory(body, buf, cx, true),
            Tab::Network => self.draw_network(body, buf, cx, true),
            Tab::Sensors => self.draw_sensors(body, buf, cx, true),
            Tab::Processes => self.draw_procs(body, buf, cx),
        }
    }

    /// Draws every pane the user turned on, each in its place.
    fn draw_overview(&mut self, body: Rect, buf: &mut Buffer, cx: &ui::Context) {
        let placed = self.panels.place(body);
        if let Some(rect) = placed.cpu {
            self.draw_cpu(rect, buf, cx, false);
        }
        if let Some(rect) = placed.memory {
            self.draw_memory(rect, buf, cx, false);
        }
        if let Some(rect) = placed.sensors {
            self.draw_sensors(rect, buf, cx, false);
        }
        if let Some(rect) = placed.network {
            self.draw_network(rect, buf, cx, false);
        }
        if let Some(rect) = placed.processes {
            self.draw_procs(rect, buf, cx);
        }
    }
}

/// The tabs are fixed: they are visited, never opened or closed.
impl Tabbed for Monitor {
    fn tab_next(&mut self) {
        self.tab_select((self.tab.index() + 1) % TABS.len());
    }

    fn tab_prev(&mut self) {
        self.tab_select((self.tab.index() + TABS.len() - 1) % TABS.len());
    }

    fn tab_select(&mut self, index: usize) {
        if let Some(tab) = TABS.get(index) {
            self.tab = *tab;
        }
    }
}
