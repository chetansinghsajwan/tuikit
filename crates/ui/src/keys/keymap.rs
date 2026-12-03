use super::chord::Chord;
use super::commands::{Command, Commands, Group};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

/// What a key press did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    /// A binding completed: run this command.
    Run(&'static str),

    /// A sequence is under way (see `Keymap::menu`).
    Pending,

    /// A started sequence was cancelled with Esc: the key is used up.
    Cancelled,

    /// A started sequence met a key nothing is bound to (`Keymap::rejected` names the sequence): the key is used up.
    NoBinding,

    /// Not bound: the key is the caller's.
    Unbound,
}

/// Why a binding could not be set by `Keymap::rebind`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebindError {
    /// The keymap has no command with this id.
    UnknownCommand(String),

    /// A key of the binding does not parse (`id` is the command it was for).
    UnparsableKey { id: String, key: String },
}

impl std::fmt::Display for RebindError {
    /// Says what could not be bound, for the log and the notice.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RebindError::UnknownCommand(id) => write!(f, "no command {id}"),
            RebindError::UnparsableKey { id, key } => write!(f, "{id}: {key} is not a key"),
        }
    }
}

impl std::error::Error for RebindError {}

/// Resolves key presses to command ids, tracking a multi-key sequence that is under way.
#[derive(Debug, Clone)]
pub struct Keymap {
    pub(super) leader: Chord,
    pub(super) commands: Vec<Command>,
    pub(super) groups: Vec<(Vec<Chord>, &'static str)>,
    pub(super) bindings: Vec<(Vec<Chord>, &'static str)>,
    pub(super) pending: Vec<Chord>,

    /// The last sequence that ended on a key nothing was bound to.
    rejected: String,

    /// What in the user's configuration could not be applied, one line each.
    problems: Vec<String>,
}

impl Keymap {
    /// A keymap for `commands`, with `leader` (a key name) standing for `leader` in bindings; the
    /// user's configuration (`ui::config`) overrides the leader and the keys. What in the
    /// configuration cannot be applied is logged and kept in `problems`.
    ///
    /// # Panics
    ///
    /// When the tool's own tables are wrong: a `leader`, a group prefix or a default key that does
    /// not parse, or a default binding for a command that is not in `commands`. They are mistakes
    /// in the code, and `Commands::problems` finds them in the tool's tests.
    pub fn new(leader: &str, commands: &Commands, groups: &[Group]) -> Keymap {
        Self::try_new(leader, commands, groups).unwrap_or_else(|mistake| panic!("{mistake}"))
    }

    /// `new` that reports a mistake in the tool's own tables instead of panicking, so a test can
    /// check the message without depending on unwinding.
    pub(crate) fn try_new(
        leader: &str,
        commands: &Commands,
        groups: &[Group],
    ) -> Result<Keymap, String> {
        let tool_leader =
            Chord::parse(leader).ok_or_else(|| format!("the leader {leader} is not a key"))?;
        let mut problems = Vec::new();
        let leader = match crate::config::get().leader.as_deref() {
            Some(word) => Chord::parse(word).unwrap_or_else(|| {
                problems.push(format!("leader: {word} is not a key"));
                tool_leader
            }),
            None => tool_leader,
        };

        let mut map = Keymap {
            leader,
            commands: commands.commands.to_vec(),
            groups: Vec::new(),
            bindings: Vec::new(),
            pending: Vec::new(),
            rejected: String::new(),
            problems,
        };

        for g in groups {
            let seq = map
                .sequence(g.prefix)
                .ok_or_else(|| format!("the group prefix {} is not a key sequence", g.prefix))?;
            map.groups.push((seq, g.name));
        }

        for b in &commands.default_bindings {
            if !map.commands.iter().any(|a| a.id == b.id) {
                return Err(format!("a default binding for {}, which is not a command", b.id));
            }

            for k in b.keys {
                let seq = map.sequence(k).ok_or_else(|| {
                    format!("{} has the default key {k}, which is not a key", b.id)
                })?;
                map.bindings.push((seq, b.id));
            }
        }

        map.apply_config();
        for problem in &map.problems {
            log::warn!("config: {problem}");
        }
        Ok(map)
    }

    /// What in the user's configuration could not be applied (an unparsable key or leader), one
    /// line each, for the tool to show.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// The user's bindings (`ui::config`). The shared file is read by every tool, so it may name
    /// the commands of another tool: a command this keymap does not have is only logged at debug
    /// level, and a key that does not parse is a problem.
    fn apply_config(&mut self) {
        let cfg = crate::config::get();
        for (id, keys) in &cfg.keys {
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            match self.rebind(id, &keys) {
                Ok(()) => {}
                Err(e @ RebindError::UnknownCommand(_)) => log::debug!("config: {e}"),
                Err(e) => self.problems.push(e.to_string()),
            }
        }
    }

    /// Read a binding such as `leader v c` into its chords, with `leader` replaced by the
    /// leader key.
    fn sequence(&self, s: &str) -> Option<Vec<Chord>> {
        s.split_whitespace()
            .map(|w| if w == "leader" { Some(self.leader) } else { Chord::parse(w) })
            .collect()
    }

    /// Replace the bindings of `id` (user configuration) with `keys`, and take each key from the
    /// command that had it. Fails, changing nothing, when `id` is not a command or a key does not
    /// parse.
    pub fn rebind(&mut self, id: &str, keys: &[&str]) -> Result<(), RebindError> {
        let Some(command) = self.commands.iter().find(|c| c.id == id) else {
            return Err(RebindError::UnknownCommand(id.to_string()));
        };
        let id = command.id;

        let mut sequences = Vec::with_capacity(keys.len());
        for key in keys {
            let seq = self.sequence(key).ok_or_else(|| RebindError::UnparsableKey {
                id: id.to_string(),
                key: key.to_string(),
            })?;
            sequences.push(seq);
        }

        self.bindings.retain(|(_, i)| *i != id);
        for seq in sequences {
            // A key the user gives to this command is no longer another one's.
            self.bindings.retain(|(s, i)| !(*s == seq && *i != id));
            self.bindings.push((seq, id));
        }
        Ok(())
    }

    /// Every command the keymap was built with, for the palette and the help.
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// The keys bound to `id`, as shown (`space v c`, `j / down`).
    pub fn keys_of(&self, id: &str) -> String {
        let shown: Vec<String> = self
            .bindings
            .iter()
            .filter(|(_, i)| *i == id)
            .map(|(seq, _)| seq.iter().map(Chord::label).collect::<Vec<_>>().join(" "))
            .collect();
        shown.join(" / ")
    }

    /// The sequence behind the last `Feed::NoBinding` (`space z`), for the warning.
    pub fn rejected(&self) -> &str {
        &self.rejected
    }

    /// Whether a multi-key sequence has been started.
    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Drop a started sequence, for when the tool closes the menu another way.
    pub fn cancel(&mut self) {
        self.pending.clear();
    }

    /// Take one key press: run a finished binding, continue or cancel a sequence, or return the
    /// key to the caller.
    pub fn feed(&mut self, key: &KeyEvent) -> Feed {
        let chord = Chord::from_event(key);
        if !self.pending.is_empty() && chord.code == KeyCode::Esc && !chord.ctrl && !chord.alt {
            self.pending.clear();
            return Feed::Cancelled;
        }

        self.pending.push(chord);
        if let Some((_, id)) = self.bindings.iter().find(|(seq, _)| *seq == self.pending) {
            self.pending.clear();
            return Feed::Run(id);
        }

        let n = self.pending.len();
        let longer =
            self.bindings.iter().any(|(seq, _)| seq.len() > n && seq[..n] == self.pending[..]);
        if longer {
            return Feed::Pending;
        }

        if n > 1 {
            // A key nothing is bound to inside a menu: name it, drop it, and keep the menu open.
            self.rejected = self.pending.iter().map(Chord::label).collect::<Vec<_>>().join(" ");
            self.pending.pop();
            return Feed::NoBinding;
        }

        self.pending.clear();
        Feed::Unbound
    }
}
