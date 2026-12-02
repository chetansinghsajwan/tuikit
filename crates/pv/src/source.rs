//! What a preview is of, and the one function that makes it.

use crate::{Error, Options, View, commit, diff, dir, markdown, media, pdf, tabular, text};
use diff::Anchors;
use git_core::Side;
use ratatui::text::Line;
use std::path::Path;

/// What to preview.
#[derive(Debug, Clone, Copy)]
pub enum Source<'a> {
    /// A file or a folder on disk.
    Path(&'a Path),

    /// A flat listing of a folder: dot files and ignored files too, with sizes.
    Listing(&'a Path),

    /// Text that is not (as shown) on disk, such as an editor buffer with unsaved changes. `name`
    /// only picks the syntax; there are no git marks.
    Text { name: &'a Path, bytes: &'a [u8] },

    /// A commit (hash, ref name or stash entry) of the repository at `root`.
    Commit { root: &'a Path, rev: &'a str },

    /// The difference between two commits: `base` against `rev` (with `None`, `rev` against its
    /// parent). `to_label` names the `rev` side in the header when it is not a commit of its own
    /// (the work tree).
    Range { root: &'a Path, base: Option<&'a str>, rev: &'a str, to_label: Option<&'a str> },

    /// The diff of `rev` for the files at `prefix`: one file, or every file below a folder (an
    /// empty prefix is the whole patch without the commit's header).
    CommitFiles { root: &'a Path, rev: &'a str, prefix: &'a str },

    /// The uncommitted change of one file (`path`, relative to the work tree): staged or unstaged.
    FileDiff { root: &'a Path, path: &'a Path, side: Side },

    /// A unified diff given as text, drawn like the patch views draw it.
    Patch(&'a str),
}

/// A finished preview.
#[derive(Debug, Clone, Default)]
pub struct Preview {
    /// The drawn lines.
    pub lines: Vec<Line<'static>>,

    /// Where the files and hunks of a patch start; empty for anything that is not a patch.
    pub anchors: Anchors,
}

impl From<Vec<Line<'static>>> for Preview {
    fn from(lines: Vec<Line<'static>>) -> Self {
        Preview { lines, anchors: Anchors::default() }
    }
}

/// Makes the preview of `source` in the room `opts` gives, shown as `view` says.
pub fn preview(
    source: Source,
    cx: &ui::Context,
    opts: &Options,
    view: &View,
) -> Result<Preview, Error> {
    match source {
        Source::Path(path) => preview_path(path, cx, opts, view).map(Preview::from),
        Source::Listing(dir) => dir::list(dir, cx, opts).map(Preview::from),
        Source::Text { name, bytes } => preview_text(name, bytes, cx, opts).map(Preview::from),
        Source::Commit { root, rev } => {
            marked(commit::render_range_marked(root, None, rev, None, cx, opts, view))
        }
        Source::Range { root, base, rev, to_label } => {
            marked(commit::render_range_marked(root, base, rev, to_label, cx, opts, view))
        }
        Source::CommitFiles { root, rev, prefix } => {
            marked(commit::render_files_marked(root, rev, prefix, cx, opts, view))
        }
        Source::FileDiff { root, path, side } => {
            marked(commit::render_file_diff_marked(root, path, side, cx, opts, view))
        }
        Source::Patch(text) => Ok(marked_pair(diff::render_unified(text, cx, opts, view))),
    }
}

/// A preview from lines and the anchors that came with them.
fn marked_pair((lines, anchors): (Vec<Line<'static>>, Anchors)) -> Preview {
    Preview { lines, anchors }
}

/// The same for a render that can fail.
fn marked(made: Result<(Vec<Line<'static>>, Anchors), Error>) -> Result<Preview, Error> {
    made.map(|(lines, anchors)| Preview { lines, anchors })
}

/// Markdown files show rendered (no markup) unless a line is to be focused, which needs the source.
fn rendered_markdown(
    name: &Path,
    text: &[u8],
    cx: &ui::Context,
    opts: &Options,
) -> Option<Vec<Line<'static>>> {
    if !markdown::is_markdown(name) || opts.focus.is_some() {
        return None;
    }
    let text = std::str::from_utf8(text).ok()?;
    let mut lines = markdown::render_in(text, cx, opts.width.unwrap_or(80), name.parent()).lines;
    if let Some(h) = opts.height {
        lines.truncate(usize::from(h));
    }
    Some(lines)
}

/// Preview of text that is not on disk.
fn preview_text(
    name: &Path,
    text: &[u8],
    cx: &ui::Context,
    opts: &Options,
) -> Result<Vec<Line<'static>>, Error> {
    if let Some(lines) = rendered_markdown(name, text, cx, opts) {
        return Ok(lines);
    }
    text::render_bytes(name, text, cx, opts, false)
}

/// Preview of the file or folder at `path`.
fn preview_path(
    path: &Path,
    cx: &ui::Context,
    opts: &Options,
    view: &View,
) -> Result<Vec<Line<'static>>, Error> {
    let meta = std::fs::metadata(path)?;
    if meta.is_dir() {
        dir::render(path, cx, opts)
    } else if meta.is_file() {
        if let Some(kind) = media::kind(path) {
            return media::render(path, kind, cx, opts);
        }
        if pdf::is_pdf(path) {
            return pdf::render(path, cx, opts);
        }
        if let Some(kind) = tabular::kind(path).filter(|_| !view.raw_tables) {
            return tabular::render(path, kind, cx, opts);
        }
        if markdown::is_markdown(path) && opts.focus.is_none() {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(
                &mut std::io::Read::take(std::fs::File::open(path)?, 1 << 20),
                &mut buf,
            )?;
            if let Some(lines) = rendered_markdown(path, &buf, cx, opts) {
                return Ok(lines);
            }
        }
        text::render(path, cx, opts)
    } else {
        Err(Error::NotFound)
    }
}
