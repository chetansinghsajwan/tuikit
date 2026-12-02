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

/// Let the user pick one of `rows` by name with the shared picker (`pick`, which must be
/// on `PATH`): the command palette of `tool`. Basic rows (movement and the like) are left out, the
/// columns have labels and a rule separates the search line from the results. `Ok(None)` when
/// the user cancelled or picked nothing; `Err` with what to tell the user when `pick` could not
/// run (not on `PATH`, could not be fed, ended with a failure); the cause is also logged. Inside
/// zellij `pick` is a floating pane over the tool, so the caller keeps its screen; elsewhere it
/// gives the terminal to `pick` first.
pub fn choose(tool: &str, rows: &[Row], title: &str) -> Result<Option<&'static str>, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    // The commands run last come first (like VS Code and Zed), the rest in the tool's order.
    let rows: Vec<&Row> = crate::recent::order(
        rows.iter().filter(|r| !r.basic).collect(),
        &crate::recent::load(tool),
        |r| r.id,
    );

    let name_w =
        rows.iter().map(|r| r.name.chars().count()).max().unwrap_or(0).max("Command".len());
    let keys_w =
        rows.iter().map(|r| r.keys.chars().count()).max().unwrap_or(0).min(24).max("Keys".len());

    let mut input = format!("{:<name_w$}  {:<keys_w$}  Description\n", "Command", "Keys");
    for r in &rows {
        input
            .push_str(&format!("{:<name_w$}  {:<keys_w$}  {}\t{}\n", r.name, r.keys, r.desc, r.id));
    }

    let mut child = Command::new("pick")
        .args([
            "--no-preview",
            "--flat",
            "--header-lines",
            "1",
            "--title",
            title,
            "--delimiter",
            "\t",
            "--with-nth",
            "1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| failed(spawn_problem(&e)))?;

    let mut stdin = child.stdin.take().ok_or_else(|| failed("the picker has no input".into()))?;
    match stdin.write_all(input.as_bytes()) {
        Ok(()) => {}

        // The picker closed its input early (cancelled at once); its exit code says which.
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(e) => return Err(failed(format!("could not send the commands to `pick`: {e}"))),
    }
    drop(stdin);

    let out =
        child.wait_with_output().map_err(|e| failed(format!("could not wait for `pick`: {e}")))?;
    match out.status.code() {
        Some(code) if code == u8::from(crate::exit::Exit::Done) as i32 => {}
        Some(code)
            if code == u8::from(crate::exit::Exit::Cancelled) as i32
                || code == u8::from(crate::exit::Exit::NoMatch) as i32 =>
        {
            return Ok(None);
        }
        Some(code) => return Err(failed(format!("`pick` failed (exit code {code})"))),
        None => return Err(failed("`pick` was stopped by a signal".into())),
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let Some(line) = text.lines().next() else { return Ok(None) };
    let id = line.rsplit('\t').next().unwrap_or(line);
    let Some(picked) = rows.iter().find(|r| r.id == id).map(|r| r.id) else {
        return Err(failed(format!("`pick` returned an unknown command `{id}`")));
    };

    crate::recent::record(tool, picked);
    Ok(Some(picked))
}

/// What to tell the user when `pick` could not be started because of `e`.
pub(super) fn spawn_problem(e: &std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        "the command palette needs `pick` on PATH".into()
    } else {
        format!("could not start `pick`: {e}")
    }
}

/// Logs `problem` as a warning and returns it, so a failure is both kept and shown.
fn failed(problem: String) -> String {
    log::warn!("command palette: {problem}");
    problem
}
