//! Drawing a crate as a Graphviz graph: one box per type, trait or alias and one for the functions of
//! a module, grouped by module, one row per member, and arrows for what a row holds, what a type
//! implements and what converts into what.
//!
//! The graph comes in two forms. The static one has every row open. The interactive one, for the
//! browser (`render_interactive`), leaves a marker where a box's label goes and where an arrow
//! leaves a row, so the page can fold a box's rows and lay the graph out again: a closed box shows
//! only its title and how many rows it has, and its arrows start at the box.

use crate::link::{Edge, EdgeKind, End, Foreign, Links};
use crate::model::{Crate, Kind, Node, Requirement};
use std::collections::BTreeMap;

/// The colours of the boxes and the lines: the palette of `docs/rustdoc.css`, so the diagrams sit
/// on the API docs' dark pages as if they belonged there.
mod palette {
    pub(super) const BACKGROUND: &str = "#0b0e14";
    pub(super) const SURFACE: &str = "#11151c";
    pub(super) const BORDER: &str = "#252b37";
    pub(super) const TEXT: &str = "#e6e1cf";
    pub(super) const MUTED: &str = "#7b8794";
    pub(super) const STRUCT: &str = "#59c2ff";
    pub(super) const ENUM: &str = "#d2a6ff";
    pub(super) const TRAIT: &str = "#95e6cb";
    pub(super) const ALIAS: &str = "#ffb454";
}

/// The font of every label. Graphviz knows the width of `Courier`, so its boxes fit the text, and
/// a browser draws it in its monospace font.
const FONT: &str = "Courier";

/// The start of the marker where a foldable box's label goes (`«label:3»`; the page puts the open
/// or the closed label there), and of the marker around the port an arrow leaves a row by
/// (`«n3|:m1:e»`; the page keeps the port while the box is open). Both end with `»`.
const LABEL_MARKER: &str = "«label:n";
const PORT_MARKER: &str = "«n";
const MARKER_END: &str = "»";

/// The boxes of one module and, nested, of the modules below it.
#[derive(Default)]
struct Group {
    nodes: Vec<usize>,

    children: BTreeMap<String, Group>,
}

/// A box with more rows than this starts folded in the interactive graph.
const MAX_OPEN_ROWS: usize = 12;

/// How a box is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    /// Every row, with no fold marker: the static graph.
    Plain,

    /// Every row, with the open marker `▾`: a box of the interactive graph that can be folded.
    Open,

    /// The title and the number of rows, with the closed marker `▸`.
    Closed,
}

/// The two ways to draw a box that can be folded, as the HTML-like label of its table.
pub(crate) struct Labels {
    pub(crate) open: String,

    pub(crate) closed: String,
}

/// The interactive form of a graph: the text with its markers, how each foldable box is drawn
/// open and closed (by the node id in the text), and which boxes start closed.
pub(crate) struct Interactive {
    pub(crate) dot: String,

    pub(crate) labels: BTreeMap<String, Labels>,

    pub(crate) collapsed: Vec<String>,
}

/// Whether a box can be folded: it has rows to hide beside its title.
fn foldable(node: &Node) -> bool {
    node.members.len() >= 2
}

/// The graph of `krate` in the Graphviz language, every row open.
pub(crate) fn render(krate: &Crate, links: &Links) -> String {
    graph(krate, links, false)
}

/// The graph of `krate` for the browser, with the markers the page fills in.
pub(crate) fn render_interactive(krate: &Crate, links: &Links) -> Interactive {
    let mut labels = BTreeMap::new();
    let mut collapsed = Vec::new();

    for (index, node) in krate.nodes.iter().enumerate().filter(|(_, node)| foldable(node)) {
        let id = format!("n{index}");

        labels.insert(
            id.clone(),
            Labels { open: table(node, View::Open), closed: table(node, View::Closed) },
        );

        if node.members.len() > MAX_OPEN_ROWS {
            collapsed.push(id);
        }
    }

    Interactive { dot: graph(krate, links, true), labels, collapsed }
}

/// The graph text; `interactive` leaves the markers for the foldable boxes.
fn graph(krate: &Crate, links: &Links, interactive: bool) -> String {
    let mut out = String::new();

    out.push_str(&format!("digraph \"{}\" {{\n", escape_quoted(&krate.name)));
    out.push_str(&format!(
        "  graph [rankdir=LR, bgcolor=\"{}\", pad=0.4, nodesep=0.3, ranksep=1.1, pack=true, fontname=\"{FONT}\", fontsize=12];\n",
        palette::BACKGROUND
    ));
    out.push_str(&format!("  node [shape=plain, fontname=\"{FONT}\", fontsize=11];\n"));
    out.push_str(&format!(
        "  edge [fontname=\"{FONT}\", fontsize=12, labelfontcolor=\"{}\", labeldistance=2.5, labelangle=20, color=\"{}\", arrowsize=0.7, arrowhead=vee];\n",
        palette::TEXT,
        palette::STRUCT
    ));

    write_group(&mut out, krate, &groups(krate), "m", 1, interactive);

    for (index, foreign) in links.foreign.iter().enumerate() {
        out.push_str(&format!(
            "  f{index} [label=<{}>, URL=\"index.html#{}\", target=\"_top\"];\n",
            stub(foreign),
            escape_quoted(&foreign.crate_name)
        ));
    }

    for edge in &links.edges {
        let from_foldable =
            interactive && matches!(edge.from, End::Node(index) if foldable(&krate.nodes[index]));

        out.push_str(&format!("  {};\n", edge_line(edge, from_foldable)));
    }

    out.push_str("}\n");
    out
}

/// The boxes of `krate` sorted into the tree of its modules.
fn groups(krate: &Crate) -> Group {
    let mut root = Group::default();

    for (index, node) in krate.nodes.iter().enumerate() {
        let mut group = &mut root;

        for part in &node.module {
            group = group.children.entry(part.clone()).or_default();
        }

        group.nodes.push(index);
    }

    root
}

/// Writes the boxes of `group`, then a rounded cluster for each module below it. `id` names the
/// group in the graph; `depth` indents.
fn write_group(
    out: &mut String,
    krate: &Crate,
    group: &Group,
    id: &str,
    depth: usize,
    interactive: bool,
) {
    let indent = "  ".repeat(depth);

    for &index in &group.nodes {
        let node = &krate.nodes[index];

        let label = if interactive && foldable(node) {
            format!("{LABEL_MARKER}{index}{MARKER_END}")
        } else {
            table(node, View::Plain)
        };

        out.push_str(&format!("{indent}n{index} [label=<{label}>];\n"));
    }

    for (name, child) in &group.children {
        let child_id = format!("{id}_{name}");

        out.push_str(&format!("{indent}subgraph cluster_{child_id} {{\n"));
        out.push_str(&format!(
            "{indent}  graph [label=\"{}\", labeljust=l, style=rounded, color=\"{}\", fontcolor=\"{}\", margin=16];\n",
            escape_quoted(name),
            palette::BORDER,
            palette::MUTED
        ));
        write_group(out, krate, child, &child_id, depth + 1, interactive);
        out.push_str(&format!("{indent}}}\n"));
    }
}

/// The name of an end in the graph: `n<index>` for a box, `f<index>` for a stub.
fn id(end: End) -> String {
    match end {
        End::Node(index) => format!("n{index}"),
        End::Foreign(index) => format!("f{index}"),
    }
}

/// One arrow. A held type starts at the row that holds it (behind a marker when the box can be
/// folded, `from_foldable`); the rest start at the box.
fn edge_line(edge: &Edge, from_foldable: bool) -> String {
    let (from, to) = (id(edge.from), id(edge.to));

    match &edge.kind {
        EdgeKind::Holds { member, cardinality } => {
            let label = cardinality
                .label()
                .map(|label| format!(" [headlabel=\"{label}\"]"))
                .unwrap_or_default();

            let port = format!(":m{member}:e");

            let source = if from_foldable {
                // `from` is `n<index>`; the marker holds the index and the port.
                format!("{PORT_MARKER}{}|{port}{MARKER_END}", &from[1..])
            } else {
                port
            };

            format!("{from}{source} -> {to}{label}")
        }
        EdgeKind::Implements => format!(
            "{from} -> {to} [style=dashed, arrowhead=onormal, color=\"{}\"]",
            palette::TRAIT
        ),
        EdgeKind::Converts => {
            format!("{from} -> {to} [style=dotted, color=\"{}\"]", palette::ALIAS)
        }
    }
}

/// The small dashed box of a type of another crate: its crate and name, linking to that crate's
/// diagram.
fn stub(foreign: &Foreign) -> String {
    format!(
        "<table border=\"1\" style=\"rounded,dashed\" color=\"{}\" cellborder=\"0\" cellspacing=\"0\" cellpadding=\"4\"><tr><td><font color=\"{}\">{}::</font><font color=\"{}\"><b>{}</b></font></td></tr></table>",
        palette::MUTED,
        palette::MUTED,
        escape_html(&foreign.crate_name),
        palette::TEXT,
        escape_html(&foreign.name)
    )
}

/// The colour of a box's kind word.
fn accent(kind: Kind) -> &'static str {
    match kind {
        Kind::Struct => palette::STRUCT,
        Kind::Enum => palette::ENUM,
        Kind::Trait => palette::TRAIT,
        Kind::Alias => palette::ALIAS,
        Kind::Functions => palette::MUTED,
    }
}

/// What a box's rows are called in the line that stands for them when it is closed.
fn rows_called(kind: Kind) -> &'static str {
    match kind {
        Kind::Struct => "fields",
        Kind::Enum => "variants",
        Kind::Trait => "items",
        Kind::Alias => "rows",
        Kind::Functions => "functions",
    }
}

/// The HTML-like table Graphviz draws for one box: a title (with a trait's supertraits), a rule,
/// then a row per member, or in the closed view one line saying how many there are. Each row has a
/// port (`m<index>`) on its last cell, so the arrows start at the right edge of the box and never
/// cross the text.
fn table(node: &Node, view: View) -> String {
    let mut html = format!(
        "<table border=\"1\" style=\"rounded\" color=\"{}\" bgcolor=\"{}\" cellborder=\"0\" cellspacing=\"0\" cellpadding=\"4\">",
        palette::BORDER,
        palette::SURFACE
    );

    let bounds = if node.bounds.is_empty() {
        String::new()
    } else {
        format!(
            " <font color=\"{}\">: {}</font>",
            palette::MUTED,
            escape_html(&node.bounds.join(" + "))
        )
    };

    // A trait's rows start with a mark for whether an `impl` has to provide the item.
    let columns = if node.kind == Kind::Trait { 3 } else { 2 };

    // The marker of a box that can be folded: open `▾`, closed `▸`.
    let fold = match view {
        View::Plain => String::new(),
        View::Open => format!("<font color=\"{}\">▾ </font>", palette::MUTED),
        View::Closed => format!("<font color=\"{}\">▸ </font>", palette::MUTED),
    };

    html.push_str(&format!(
        "<tr><td colspan=\"{columns}\">{fold}<font color=\"{}\" point-size=\"9\">{}</font> <font color=\"{}\"><b>{}</b></font>{bounds}</td></tr>",
        accent(node.kind),
        node.kind.word(),
        palette::TEXT,
        escape_html(&node.name)
    ));

    if !node.members.is_empty() {
        html.push_str("<hr/>");
    }

    if view == View::Closed {
        html.push_str(&format!(
            "<tr><td colspan=\"{columns}\" align=\"left\"><font color=\"{}\">{} {}</font></td></tr></table>",
            palette::MUTED,
            node.members.len(),
            rows_called(node.kind)
        ));

        return html;
    }

    for (index, member) in node.members.iter().enumerate() {
        // Graphviz rejects an empty `<font>`, so a variant that carries nothing gets an empty cell.
        let ty = if member.ty.is_empty() {
            String::new()
        } else {
            format!("<font color=\"{}\">{}</font>", palette::MUTED, escape_html(&member.ty))
        };

        let mark = match member.requirement {
            Some(Requirement::Required) => {
                format!("<td><font color=\"{}\">●</font></td>", palette::TRAIT)
            }
            Some(Requirement::Provided) => {
                format!("<td><font color=\"{}\">○</font></td>", palette::MUTED)
            }
            None => String::new(),
        };

        html.push_str(&format!(
            "<tr>{mark}<td align=\"left\"><font color=\"{}\">{}</font></td><td port=\"m{index}\" align=\"left\">{ty}</td></tr>",
            palette::TEXT,
            escape_html(&member.name)
        ));
    }

    html.push_str("</table>");
    html
}

/// `text` safe inside an HTML-like label.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// `text` safe inside a quoted Graphviz string.
fn escape_quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}
