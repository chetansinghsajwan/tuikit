use super::chord::Chord;

/// A named thing a tool can do. Which keys run it is a separate matter (see [`Binding`]): an
/// command with no binding stays reachable from the command palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Stable id, `area.verb`: what the tool matches on and what config refers to.
    pub id: &'static str,

    /// Short name, shown in menus and the palette.
    pub name: &'static str,
    pub desc: &'static str,

    /// Navigation and other keys everyone knows: left out of the command palette (the `?`
    /// help still lists them).
    pub basic: bool,
}

/// The keys that run a command, by its id (see the module docs for the syntax). A tool declares
/// the default ones; the user's own replace them. A binding whose id names no registered command
/// is a mistake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub id: &'static str,
    pub keys: &'static [&'static str],
}

/// The commands a keymap offers and the default bindings of some of them. Tools and shells build
/// one from their tables, so commands and bindings travel together without being one thing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Commands {
    pub commands: Vec<Command>,
    pub default_bindings: Vec<Binding>,
}

impl Commands {
    /// A set from one table of commands and one of default bindings.
    pub fn of(commands: &[Command], default_bindings: &[Binding]) -> Commands {
        let mut set = Commands::default();
        set.add(commands, default_bindings);
        set
    }

    /// Adds a table of commands and a table of default bindings to the set. A binding for a command
    /// that already has one replaces it, so a tool can give a shared command (`nav.top`) its own
    /// keys, as the shared table is added first.
    pub fn add(&mut self, commands: &[Command], default_bindings: &[Binding]) {
        self.commands.extend_from_slice(commands);
        for binding in default_bindings {
            self.default_bindings.retain(|own| own.id != binding.id);
            self.default_bindings.push(binding.clone());
        }
    }

    /// What is wrong with the set, one line each (empty when it is sound): a command with no name or
    /// description or an id used twice, a binding for no command or with no keys, a key that does not
    /// parse, or a key bound twice. Every tool's tests assert it is empty.
    pub fn problems(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut ids = std::collections::HashSet::new();
        for a in &self.commands {
            if a.name.is_empty() || a.desc.is_empty() {
                found.push(format!("{} has no name or description", a.id));
            }
            if !ids.insert(a.id) {
                found.push(format!("duplicate command {}", a.id));
            }
        }
        let mut shown = std::collections::HashSet::new();
        for b in &self.default_bindings {
            if !ids.contains(b.id) {
                found.push(format!("binding for unknown command {}", b.id));
            }
            if b.keys.is_empty() {
                found.push(format!("{} has no keys", b.id));
            }
            for k in b.keys {
                let parsable =
                    k.split_whitespace().all(|w| w == "leader" || Chord::parse(w).is_some());
                if !parsable {
                    found.push(format!("{} has an unparsable key {k}", b.id));
                }
                if !shown.insert(*k) {
                    found.push(format!("key {k} bound twice"));
                }
            }
        }
        found
    }

    /// Adds everything of `other` to the set.
    pub fn extend(&mut self, other: &Commands) {
        self.add(&other.commands, &other.default_bindings);
    }
}

/// A name for the menu behind a key prefix: `leader v` is "view".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    pub prefix: &'static str,
    pub name: &'static str,
}
