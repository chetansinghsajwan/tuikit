//! Drawing a crate as a Graphviz graph: one box per type, trait or alias, grouped by module, one
//! row per member, and arrows for what a row holds, what a type implements and what converts into
//! what.

use crate::link::{Edge, EdgeKind, Links};
use crate::model::{Crate, Kind, Node};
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

/// The boxes of one module and, nested, of the modules below it.
#[derive(Default)]
struct Group {
    nodes: Vec<usize>,

    children: BTreeMap<String, Group>,
}

/// The graph of `krate` in the Graphviz language.
pub(crate) fn render(krate: &Crate, links: &Links) -> String {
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

    write_group(&mut out, krate, &groups(krate), "m", 1);

    for edge in &links.edges {
        out.push_str(&format!("  {};\n", edge_line(edge)));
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
fn write_group(out: &mut String, krate: &Crate, group: &Group, id: &str, depth: usize) {
    let indent = "  ".repeat(depth);

    for &index in &group.nodes {
        out.push_str(&format!("{indent}n{index} [label=<{}>];\n", table(&krate.nodes[index])));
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
        write_group(out, krate, child, &child_id, depth + 1);
        out.push_str(&format!("{indent}}}\n"));
    }
}

/// One arrow. A held type starts at the row that holds it; the rest start at the box.
fn edge_line(edge: &Edge) -> String {
    match &edge.kind {
        EdgeKind::Holds { member, cardinality } => {
            let label = cardinality
                .label()
                .map(|label| format!(" [headlabel=\"{label}\"]"))
                .unwrap_or_default();

            format!("n{}:m{member}:e -> n{}{label}", edge.from, edge.to)
        }
        EdgeKind::Implements => format!(
            "n{} -> n{} [style=dashed, arrowhead=onormal, color=\"{}\"]",
            edge.from,
            edge.to,
            palette::TRAIT
        ),
        EdgeKind::Converts => {
            format!("n{} -> n{} [style=dotted, color=\"{}\"]", edge.from, edge.to, palette::ALIAS)
        }
    }
}

/// The colour of a box's kind word.
fn accent(kind: Kind) -> &'static str {
    match kind {
        Kind::Struct => palette::STRUCT,
        Kind::Enum => palette::ENUM,
        Kind::Trait => palette::TRAIT,
        Kind::Alias => palette::ALIAS,
    }
}

/// The HTML-like table Graphviz draws for one box: a title (with a trait's supertraits), a rule,
/// then a row per member. Each row has a port (`m<index>`) on its last cell, so the arrows start
/// at the right edge of the box and never cross the text.
fn table(node: &Node) -> String {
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

    html.push_str(&format!(
        "<tr><td colspan=\"2\"><font color=\"{}\" point-size=\"9\">{}</font> <font color=\"{}\"><b>{}</b></font>{bounds}</td></tr>",
        accent(node.kind),
        node.kind.word(),
        palette::TEXT,
        escape_html(&node.name)
    ));

    if !node.members.is_empty() {
        html.push_str("<hr/>");
    }

    for (index, member) in node.members.iter().enumerate() {
        // Graphviz rejects an empty `<font>`, so a variant that carries nothing gets an empty cell.
        let ty = if member.ty.is_empty() {
            String::new()
        } else {
            format!("<font color=\"{}\">{}</font>", palette::MUTED, escape_html(&member.ty))
        };

        html.push_str(&format!(
            "<tr><td align=\"left\"><font color=\"{}\">{}</font></td><td port=\"m{index}\" align=\"left\">{ty}</td></tr>",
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
