//! The page that shows every crate's diagram, grouped like the rest of the docs.

use crate::error::Error;
use crate::model::Category;
use crate::style;
use std::fs;
use std::path::Path;

/// One crate's diagram on the page.
pub(crate) struct Entry {
    pub(crate) name: String,

    pub(crate) category: Category,

    /// The picture's file name, next to the page.
    pub(crate) file: String,

    pub(crate) type_count: usize,

    pub(crate) arrow_count: usize,
}

/// What this page adds to the shared style: the groups, the diagrams and the legend.
const STYLE: &str = "\
nav { display: flex; flex-wrap: wrap; gap: .4rem 1rem; margin: 1rem 0; align-items: baseline; }
nav strong { color: #7b8794; font-weight: 600; }
h3 { font-size: 1.05rem; font-weight: 600; margin: 2rem 0 .75rem; }
h3 small { color: #7b8794; font-weight: normal; }
.diagram { overflow: auto; background: #0b0e14; border: 1px solid #252b37; border-radius: 8px; padding: 1rem; }
.diagram svg { display: block; max-width: none; height: auto; }
.legend { list-style: none; margin: 1rem 0 0; padding: 0; color: #7b8794; font-size: .9rem; }
.legend .mark { width: 44px; text-align: center; }
.legend li { display: flex; align-items: center; gap: .75rem; margin: .3rem 0; }
";

/// What the arrows mean, drawn with the same line styles as the diagrams.
const LEGEND: &str = "\
<ul class=\"legend\">
<li><svg width=\"44\" height=\"12\"><line x1=\"0\" y1=\"6\" x2=\"38\" y2=\"6\" stroke=\"#59c2ff\" stroke-width=\"1.5\"/><path d=\"M32 2 L40 6 L32 10\" fill=\"none\" stroke=\"#59c2ff\"/></svg>a field or variant holds the type; <code>*</code> any number, <code>0..1</code> optional</li>
<li><svg width=\"44\" height=\"12\"><line x1=\"0\" y1=\"6\" x2=\"32\" y2=\"6\" stroke=\"#95e6cb\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\"/><path d=\"M32 2 L40 6 L32 10 Z\" fill=\"none\" stroke=\"#95e6cb\"/></svg>the type implements the trait, or the trait extends another</li>
<li><svg width=\"44\" height=\"12\"><line x1=\"0\" y1=\"6\" x2=\"38\" y2=\"6\" stroke=\"#ffb454\" stroke-width=\"1.5\" stroke-dasharray=\"1.5 3\"/></svg>the type converts into the other: <code>impl From&lt;Source&gt; for Target</code></li>
<li><span class=\"mark\" style=\"color:#95e6cb\">●</span><span>a trait item every <code>impl</code> must provide; <b style=\"color:#7b8794\">○</b> one with a default</span></li>
<li><svg width=\"44\" height=\"14\"><rect x=\"1\" y=\"1\" width=\"40\" height=\"12\" rx=\"4\" fill=\"none\" stroke=\"#7b8794\" stroke-dasharray=\"3 2\"/></svg>a dashed box is a type of another crate (<code>ui::Theme</code>); click it to open that crate. The crate it is imported from must be a dependency.</li>
</ul>
";

/// Writes `index.html` in `out_dir`: the legend, then a group per category with a section per
/// crate and its diagram inline.
pub(crate) fn write_index(out_dir: &Path, entries: &[Entry]) -> Result<(), Error> {
    let mut html = style::head("Type diagrams", "..", STYLE);

    html.push_str("<h1>Type diagrams</h1>\n");
    html.push_str("<p class=\"note\">The public structs, enums, traits and type aliases of each library, grouped by module. A row is a field, a variant or a method.</p>\n");
    html.push_str(LEGEND);

    for category in Category::ALL {
        let group: Vec<&Entry> =
            entries.iter().filter(|entry| entry.category == category).collect();

        if group.is_empty() {
            continue;
        }

        html.push_str(&format!("<h2 id=\"{0}\">{0}</h2>\n<nav>\n", category.title()));
        for entry in &group {
            html.push_str(&format!("<a href=\"#{0}\">{0}</a>\n", entry.name));
        }
        html.push_str("</nav>\n");

        for entry in group {
            let path = out_dir.join(&entry.file);
            let svg = fs::read_to_string(&path).map_err(|source| Error::io(&path, source))?;

            html.push_str(&format!(
                "<section id=\"{name}\">\n<h3>{name} <small>{types} types, {arrows} arrows</small></h3>\n<div class=\"diagram\">{svg}</div>\n</section>\n",
                name = entry.name,
                types = entry.type_count,
                arrows = entry.arrow_count,
                svg = markup(&svg)
            ));
        }
    }

    html.push_str(style::FOOT);

    let path = out_dir.join("index.html");
    fs::write(&path, html).map_err(|source| Error::io(&path, source))
}

/// The `<svg>` element of a Graphviz file, without the XML prolog and doctype that come before it,
/// so it can sit inside the page. Inline, the page's web fonts apply to it and its links work;
/// in an `<img>` neither would.
pub(crate) fn markup(svg: &str) -> &str {
    svg.find("<svg").map_or(svg, |start| &svg[start..])
}
