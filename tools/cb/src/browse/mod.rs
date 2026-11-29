//! The browser: lists the history in a fuzzy picker and puts the chosen entry back on the
//! clipboard.

use crate::backend::Backend;
use crate::store;
use pick::{Action, Candidate, PickApp, PickTool, Picker, PickerOptions, PreviewFn, source};
use ratatui::text::Line;
use std::io;
use std::sync::Arc;

/// Exit code when the user cancelled; 130 is the shell's code for an interrupt.
const EXIT_CANCEL: u8 = 130;

/// One list row for an entry: the text on one line.
fn row(text: &str) -> String {
    text.trim().lines().map(str::trim).collect::<Vec<_>>().join(" ")
}

/// The preview of an entry: its size, then the text as it was copied.
fn preview(text: &str, width: u16, theme: &ui::Theme) -> Vec<Line<'static>> {
    let width = usize::from(width).max(1);
    let mut out = vec![
        Line::styled(
            format!("{} lines, {} characters", text.lines().count(), text.chars().count()),
            ratatui::style::Style::default().fg(theme.colors.muted.into()),
        ),
        Line::default(),
    ];
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        if chars.is_empty() {
            out.push(Line::default());
        }
        for part in chars.chunks(width) {
            out.push(Line::from(part.iter().collect::<String>()));
        }
    }
    out
}

/// What the browser starts from.
pub struct Args {
    /// The text typed in the query when the list opens.
    pub query: String,
    /// Where the chosen entry goes back to.
    pub backend: Arc<dyn Backend>,
}

/// `cb` on the shared picker app: the history in a fuzzy picker. The chosen entry goes back on the
/// clipboard through `backend`; ctrl-x deletes it and shows the list again.
pub struct Browse {
    backend: Arc<dyn Backend>,
}

impl PickTool for Browse {
    type Args = Args;

    /// Lists the stored entries, newest first.
    fn init(args: Args, notify: Arc<dyn Fn() + Send + Sync>) -> io::Result<(Picker, Browse)> {
        let entries = store::load();
        let mut picker = Picker::new(
            PickerOptions {
                mode: pick::Mode::Fuzzy,
                paths: false,
                root: std::env::current_dir()?,
                preview: true,
                git: false,
                query: args.query,
            },
            notify,
        );
        picker.set_title("Clipboard History");
        picker.set_expect(&["ctrl-x".to_string()]).map_err(io::Error::other)?;
        let f: PreviewFn = Arc::new(preview);
        picker.set_preview_fn(f);
        // The whole text is the raw line, so the selection is the entry itself.
        let rows = entries.iter().rev().map(|e| Candidate::with_raw(row(&e.text), e.text.clone()));
        source::push_candidates(&picker.injector(), rows.collect());
        Ok((picker, Browse { backend: args.backend }))
    }

    /// Puts the chosen entry back on the clipboard, or deletes it (ctrl-x) and browses the rest.
    fn finish(self, result: Action) -> io::Result<u8> {
        let (key, selection) = match result {
            Action::Accept(sel) => (String::new(), sel),
            Action::AcceptWith(k, sel) => (k, sel),
            _ => return Ok(EXIT_CANCEL),
        };
        let Some(text) = selection.into_iter().next() else {
            return Ok(1);
        };
        if key == "ctrl-x" {
            store::remove(&text)?;
            let again = Args { query: String::new(), backend: self.backend };
            let mut next = <PickApp<Browse> as app::App>::init(again)?;
            app::run("cb", &mut next)?;
            return app::App::finish(next);
        }
        self.backend.write(&text)?;
        Ok(0)
    }
}

#[cfg(test)]
mod tests;
