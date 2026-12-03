//! Drawing a crate as a Graphviz graph: one box per type, one row per member, one arrow from the
//! row to the type it holds.

use crate::link::Links;
use crate::model::{Crate, Kind, Node};

/// The colours of the box and the lines: the palette of `docs/rustdoc.css`, so the diagrams sit on
/// the API docs' dark pages as if they belonged there.
mod palette {
    pub(super) const BACKGROUND: &str = "#0b0e14";
    pub(super) const SURFACE: &str = "#11151c";
    pub(super) const BORDER: &str = "#252b37";
    pub(super) const TEXT: &str = "#e6e1cf";
    pub(super) const MUTED: &str = "#7b8794";
    pub(super) const STRUCT: &str = "#59c2ff";
    pub(super) const ENUM: &str = "#d2a6ff";
}

/// The font of every label. Graphviz knows the width of `Courier`, so its boxes fit the text, and
/// a browser draws it in its monospace font.
const FONT: &str = "Courier";

/// The graph of `krate` in the Graphviz language.
pub(crate) fn render(krate: &Crate, links: &Links) -> String {
    let mut out = String::new();

    out.push_str(&format!("digraph \"{}\" {{\n", escape_quoted(&krate.name)));
    out.push_str(&format!(
        "  graph [rankdir=LR, bgcolor=\"{}\", pad=0.4, nodesep=0.3, ranksep=1.1, pack=true];\n",
        palette::BACKGROUND
    ));
    out.push_str(&format!("  node [shape=plain, fontname=\"{FONT}\", fontsize=11];\n"));
    out.push_str(&format!(
        "  edge [fontname=\"{FONT}\", fontsize=12, labelfontcolor=\"{}\", labeldistance=2.5, labelangle=20, color=\"{}\", arrowsize=0.7, arrowhead=vee];\n",
        palette::TEXT,
        palette::STRUCT
    ));

    for (index, node) in krate.nodes.iter().enumerate() {
        out.push_str(&format!("  n{index} [label=<{}>];\n", table(node)));
    }

    for edge in &links.edges {
        let mut attributes = String::new();

        if let Some(label) = edge.cardinality.label() {
            attributes = format!(" [headlabel=\"{label}\"]");
        }

        out.push_str(&format!(
            "  n{}:m{}:e -> n{}{attributes};\n",
            edge.from, edge.member, edge.to
        ));
    }

    out.push_str("}\n");
    out
}

/// The HTML-like table Graphviz draws for one type: a title, a rule, then a row per member. Each
/// row has a port (`m<index>`) on its last cell, so the arrows start at the right edge of the box
/// and never cross the text.
fn table(node: &Node) -> String {
    let accent = match node.kind {
        Kind::Struct => palette::STRUCT,
        Kind::Enum => palette::ENUM,
    };

    let mut html = format!(
        "<table border=\"1\" style=\"rounded\" color=\"{}\" bgcolor=\"{}\" cellborder=\"0\" cellspacing=\"0\" cellpadding=\"4\">",
        palette::BORDER,
        palette::SURFACE
    );

    html.push_str(&format!(
        "<tr><td colspan=\"2\"><font color=\"{accent}\" point-size=\"9\">{}</font> <font color=\"{}\"><b>{}</b></font></td></tr>",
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
