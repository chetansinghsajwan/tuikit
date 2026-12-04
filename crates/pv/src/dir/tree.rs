//! A folder drawn as a tree: everything when it fits, else a few entries per folder as deep as the
//! room allows.

use super::entry::{Entry, entries, state_of};
use super::row::{Extra, row};
use crate::git::{self, Repo, Status};
use crate::{Error, Options};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use std::fs;
use std::path::Path;

/// Levels shown when there is room: the folder's entries are level 1.
const MAX_DEPTH: usize = 4;

/// Entries shown per folder (below the top level) when the preview is too short for everything.
const CAP: usize = 2;

/// A folder is read up to this many entries; more are reported as `N+ more`.
const READ_CAP: usize = 200;

/// Entries loaded for one preview, so a huge tree stays instant.
const NODE_CAP: usize = 3000;

/// A chain `a/b/c` of folders holding one folder each is merged into one row, up to this long.
const CHAIN_CAP: usize = 16;

/// One row of the tree: an entry with what is below it, or a run of empty folders.
struct Node {
    e: Option<Entry>,

    /// Entries below it (loaded while the depth and node budgets last).
    kids: Vec<Node>,

    /// Its listing was cut at `READ_CAP`.
    unread: bool,

    /// A folder with nothing in it.
    empty: bool,

    /// More than one empty folder in a row, shown as one line (the count); the node has no entry.
    run: usize,
}

/// Whether `path` is a folder with nothing in it (false when it cannot be read).
fn is_empty_dir(path: &Path) -> bool {
    fs::read_dir(path).map(|mut d| d.next().is_none()).unwrap_or(false)
}

/// The entries of `dir` as nodes, ordered folders with content, files, then empty folders
/// (several empty folders in a row become one `run` node). `levels` more levels are loaded.
fn load(dir: &Path, levels: usize, budget: &mut usize) -> (Vec<Node>, bool) {
    let mut all = entries(dir);
    let unread = all.len() > READ_CAP;
    all.truncate(READ_CAP);
    let (mut full, mut files, mut empties) = (Vec::new(), Vec::new(), Vec::new());
    for mut e in all {
        *budget = budget.saturating_sub(1);
        let mut node = Node { e: None, kids: Vec::new(), unread: false, empty: false, run: 0 };
        if e.is_dir {
            node.empty = is_empty_dir(&e.path);
            if !node.empty && levels > 0 && *budget > 0 {
                let (mut kids, mut cut) = load(&e.path, levels - 1, budget);
                // A folder holding only one folder reads as one row: `a/b/c`.
                for _ in 0..CHAIN_CAP {
                    let only_dir = kids.len() == 1
                        && kids[0].run == 0
                        && kids[0].e.as_ref().is_some_and(|k| k.is_dir)
                        && !cut;
                    if !only_dir {
                        break;
                    }
                    let child = kids.remove(0);
                    let ce = child.e.as_ref().expect("checked above");
                    e.name = format!("{}/{}", e.name, ce.name);
                    node.empty = child.empty;
                    (kids, cut) = (child.kids, child.unread);
                }
                node.kids = kids;
                node.unread = cut;
            }
        }
        let is_dir = e.is_dir;
        node.e = Some(e);
        if is_dir && node.empty {
            empties.push(node);
        } else if is_dir {
            full.push(node);
        } else {
            files.push(node);
        }
    }
    let mut out = full;
    out.extend(files);
    match empties.len() {
        0 => {}
        1 => out.extend(empties),
        n => out.push(Node { e: None, kids: Vec::new(), unread: false, empty: false, run: n }),
    }
    (out, unread)
}

/// How many entries a node stands for in a `… N more` count.
fn weight(n: &Node) -> usize {
    if n.run > 0 { n.run } else { 1 }
}

/// What the folder walk passes along: the context, the options and the git status.
struct Walk<'a> {
    cx: &'a ui::Context<'a>,
    opts: &'a Options,
    git: &'a Option<(Repo, Status)>,
}

/// Flatten `nodes` into rows. With `cap`, each folder below the top level shows that
/// many entries and then a `… N more` row; folders are expanded down to `depth` levels.
fn flatten(
    walk: &Walk,
    nodes: &[Node],
    unread: bool,
    level: usize,
    cap: Option<usize>,
    depth: usize,
    out: &mut Vec<Line<'static>>,
) {
    let c = &walk.cx.theme.colors;
    let shown = match cap {
        Some(n) if level >= 2 && nodes.len() > n => &nodes[..n],
        _ => nodes,
    };
    let hidden: usize = nodes[shown.len()..].iter().map(weight).sum();
    let more = hidden > 0 || unread;
    // Remarks (`… 3 more`) start under the names, after the guides and the icon column.
    let remark = |text: String, style: Style| {
        Line::from(vec![
            ui::components::tree::guides(walk.cx, level - 1),
            Span::styled(format!("  {text}"), style),
        ])
    };
    for n in shown {
        if n.run > 0 {
            out.push(remark(format!("· {} empty folders", n.run), Style::new().fg(c.muted.into())));
            continue;
        }
        let e = n.e.as_ref().expect("a node without a run has an entry");
        let open = !n.kids.is_empty() && level < depth;
        out.push(row(
            level - 1,
            open,
            e,
            walk.opts,
            state_of(e, walk.git),
            walk.cx,
            Extra { note: if n.empty { Some("(empty)") } else { None }, size: false },
        ));
        if open {
            flatten(walk, &n.kids, n.unread, level + 1, cap, depth, out);
        }
    }
    if more {
        let text = match (unread, hidden) {
            (false, n) => format!("… {n} more"),
            (true, 0) => "… more not shown".to_string(),
            (true, n) => format!("… {n}+ more"),
        };
        out.push(remark(text, Style::new().fg(c.muted.into()).add_modifier(Modifier::BOLD)));
    }
}

/// Preview of the folder at `path`: its entries as a tree, with git state and metadata.
pub(crate) fn render(
    path: &Path,
    cx: &ui::Context,
    opts: &Options,
) -> Result<Vec<Line<'static>>, Error> {
    let limit = opts.height_or(usize::MAX);
    let git = if opts.git { git::load(path) } else { None };
    let mut budget = NODE_CAP;
    let (tree, unread) = load(path, MAX_DEPTH - 1, &mut budget);
    let walk = Walk { cx, opts, git: &git };

    let build = |cap: Option<usize>, depth: usize| {
        let mut out = Vec::new();
        flatten(&walk, &tree, unread, 1, cap, depth, &mut out);
        out
    };

    // Everything, if it fits.
    let full = build(None, MAX_DEPTH);
    if full.len() <= limit {
        return Ok(full);
    }

    // Else a few entries per folder, as deep as the room allows.
    for depth in (1..=MAX_DEPTH).rev() {
        let rows = build(Some(CAP), depth);
        if rows.len() <= limit {
            return Ok(rows);
        }
    }

    let mut rows = build(Some(CAP), 1);
    rows.truncate(limit);
    Ok(rows)
}
