//! The front page of the docs: every crate grouped as libraries, panels and tools, each with its
//! summary and links to its API and its diagram.

use crate::error::Error;
use crate::model::Crate;
use crate::style;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// What this page adds to the shared style: the groups of cards.
const STYLE: &str = "\
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: .75rem; }
.card { background: #11151c; border: 1px solid #252b37; border-radius: 8px; padding: 1rem 1.25rem; }
.card:hover { border-color: #59c2ff; }
.card .name { font-weight: 600; color: #59c2ff; font-family: 'JetBrainsMono Nerd Font', ui-monospace, monospace; }
.card p { margin: .25rem 0 .75rem; color: #7b8794; font-size: .9rem; }
.card .links { display: flex; gap: 1rem; font-size: .9rem; }
";

/// Writes the front page to `path` (at the root of the docs). `drawn` names the crates that have a
/// diagram, the only ones that link to one.
pub(crate) fn write(path: &Path, crates: &[Crate], drawn: &HashSet<String>) -> Result<(), Error> {
    let mut html = style::head("tuikit docs", ".", STYLE);

    html.push_str("<h1>tuikit</h1>\n<p class=\"note\">The toolkit's crates and the tools built on them. Each crate has its API reference and, where it declares types, a diagram of how they relate; <a href=\"erd/index.html\">all diagrams</a> are on one page.</p>\n");

    for category in crate::model::Category::ALL {
        let mut group: Vec<&Crate> = crates.iter().filter(|c| c.category == category).collect();
        group.sort_by(|a, b| a.name.cmp(&b.name));

        if group.is_empty() {
            continue;
        }

        html.push_str(&format!(
            "<h2>{}</h2>\n<p class=\"note\">{}</p>\n<div class=\"grid\">\n",
            category.title(),
            style::escape(category.blurb())
        ));

        for krate in group {
            let diagram = if drawn.contains(&krate.name) {
                format!(" <a href=\"erd/index.html#{}\">Diagram</a>", style::escape(&krate.name))
            } else {
                String::new()
            };

            html.push_str(&format!(
                "<div class=\"card\">\n<div class=\"name\">{name}</div>\n<p>{summary}</p>\n<div class=\"links\"><a href=\"{lib}/index.html\">API</a>{diagram}</div>\n</div>\n",
                name = style::escape(&krate.name),
                summary = style::inline_code(&krate.summary),
                lib = style::escape(&krate.lib_name)
            ));
        }

        html.push_str("</div>\n");
    }

    html.push_str(style::FOOT);
    fs::write(path, html).map_err(|source| Error::io(path, source))
}
