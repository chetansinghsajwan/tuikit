/// One command as the palette and the help list it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: &'static str,
    pub name: std::borrow::Cow<'static, str>,

    /// The keys bound to it, as shown (`space v c`, `j / down`).
    pub keys: String,
    pub desc: std::borrow::Cow<'static, str>,
    pub basic: bool,
}

impl super::keymap::Keymap {
    /// Every command, in the order the tool declared them.
    pub fn rows(&self) -> Vec<Row> {
        self.commands
            .iter()
            .map(|a| Row {
                id: a.id,
                name: a.name.into(),
                keys: self.keys_of(a.id),
                desc: a.desc.into(),
                basic: a.basic,
            })
            .collect()
    }
}
