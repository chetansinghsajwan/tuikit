//! The page that shows every crate's diagram.

use crate::error::Error;
use std::fs;
use std::path::Path;

/// One crate's diagram on the page.
pub(crate) struct Entry {
    pub(crate) name: String,

    /// The picture's file name, next to the page.
    pub(crate) file: String,

    pub(crate) type_count: usize,

    pub(crate) arrow_count: usize,
}

/// The look of the page: the palette of `docs/rustdoc.css`.
const STYLE: &str = "\
:root { color-scheme: dark; }
body { margin: 0; background: #0b0e14; color: #e6e1cf; font: 16px/1.6 system-ui, sans-serif; }
main { max-width: 1200px; margin: 0 auto; padding: 2rem 1rem 4rem; }
a { color: #59c2ff; text-decoration: none; }
a:hover { text-decoration: underline; }
h1 { font-size: 1.6rem; margin: 0 0 .25rem; }
h2 { font-size: 1.2rem; margin: 2.5rem 0 .75rem; padding-bottom: .4rem; border-bottom: 1px solid #252b37; }
h2 small, .note { color: #7b8794; font-weight: normal; }
nav { display: flex; flex-wrap: wrap; gap: .4rem 1rem; margin: 1rem 0; }
.diagram { overflow: auto; background: #0b0e14; border: 1px solid #252b37; border-radius: 8px; padding: 1rem; }
.diagram img { display: block; max-width: none; }
code { background: #1a1f29; border-radius: 4px; padding: 0 .3em; }
";

/// Writes `index.html` in `out_dir`, with a section per crate.
pub(crate) fn write_index(out_dir: &Path, entries: &[Entry]) -> Result<(), Error> {
    let mut html = String::from("<!doctype html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str("<title>Type diagrams</title>\n");
    html.push_str(&format!("<style>\n{STYLE}</style>\n</head>\n<body>\n<main>\n"));
    html.push_str("<h1>Type diagrams</h1>\n");
    html.push_str("<p class=\"note\">The public structs and enums of each library. A row is a field or a variant; an arrow runs from it to the type it holds, marked <code>*</code> for any number and <code>0..1</code> for an optional one. Types of other crates are not drawn.</p>\n");

    html.push_str("<nav>\n");
    for entry in entries {
        html.push_str(&format!("<a href=\"#{0}\">{0}</a>\n", entry.name));
    }
    html.push_str("</nav>\n");

    for entry in entries {
        html.push_str(&format!(
            "<section id=\"{name}\">\n<h2>{name} <small>{types} types, {arrows} arrows</small></h2>\n<div class=\"diagram\"><a href=\"{file}\"><img src=\"{file}\" alt=\"Types of {name} and how they hold each other\"></a></div>\n</section>\n",
            name = entry.name,
            types = entry.type_count,
            arrows = entry.arrow_count,
            file = entry.file
        ));
    }

    html.push_str("</main>\n</body>\n</html>\n");

    let path = out_dir.join("index.html");
    fs::write(&path, html).map_err(|source| Error::io(&path, source))
}
