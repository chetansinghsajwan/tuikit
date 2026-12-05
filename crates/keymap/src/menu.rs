use super::chord::Chord;
use super::keymap::Keymap;

/// The name of the popup that lists what can follow the leader key.
pub const MENU_TITLE: &str = "Quick Keys";

/// One row of the which-key menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    pub key: String,
    pub name: String,

    /// Opens a deeper menu.
    pub group: bool,
}

/// What can follow the keys typed so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// The keys typed so far, as shown (`space v`).
    pub title: String,
    pub entries: Vec<MenuEntry>,
}

impl Keymap {
    /// The menu for a started sequence, or `None` when nothing is pending.
    pub fn menu(&self) -> Option<Menu> {
        if self.pending.is_empty() {
            return None;
        }
        let n = self.pending.len();
        let mut entries: Vec<MenuEntry> = Vec::new();
        for (seq, id) in &self.bindings {
            if seq.len() <= n || seq[..n] != self.pending[..] {
                continue;
            }
            let next = seq[n];
            if entries.iter().any(|e| e.key == next.label()) {
                continue;
            }
            if seq.len() == n + 1 {
                let name = self.commands.iter().find(|a| a.id == *id).map(|a| a.name).unwrap_or(id);
                entries.push(MenuEntry { key: next.label(), name: name.to_string(), group: false });
            } else {
                let mut prefix = self.pending.clone();
                prefix.push(next);
                let name = self
                    .groups
                    .iter()
                    .find(|(p, _)| *p == prefix)
                    .map(|(_, name)| *name)
                    .unwrap_or("more");
                entries.push(MenuEntry { key: next.label(), name: name.to_string(), group: true });
            }
        }
        entries.sort_by(|a, b| {
            a.key.to_lowercase().cmp(&b.key.to_lowercase()).then(a.key.cmp(&b.key))
        });
        let title = if self.pending[0] == self.leader {
            let deeper: Vec<String> = self.pending.iter().skip(1).map(Chord::label).collect();
            if deeper.is_empty() {
                MENU_TITLE.to_string()
            } else {
                format!("{MENU_TITLE} · {}", deeper.join(" "))
            }
        } else {
            // A prefix that is not the leader (`g`) is named by its group, else by its keys.
            self.groups.iter().find(|(prefix, _)| *prefix == self.pending).map_or_else(
                || self.pending.iter().map(Chord::label).collect::<Vec<_>>().join(" "),
                |(_, name)| name.to_string(),
            )
        };
        Some(Menu { title, entries })
    }
}
