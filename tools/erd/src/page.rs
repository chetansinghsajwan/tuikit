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

/// The look of the page: the palette and fonts of `docs/rustdoc.css` (`task fonts` writes the
/// files to `fonts/`, next to this page's folder).
const STYLE: &str = "\
@font-face { font-family: 'Poppins'; font-weight: 400; font-display: swap; src: url('../fonts/Poppins-Regular.woff2') format('woff2'); }
@font-face { font-family: 'Poppins'; font-weight: 600; font-display: swap; src: url('../fonts/Poppins-SemiBold.woff2') format('woff2'); }
@font-face { font-family: 'JetBrainsMono Nerd Font'; font-weight: 400; font-display: swap; src: url('../fonts/JetBrainsMonoNerdFont-Regular.woff2') format('woff2'); }
:root { color-scheme: dark; }
body { margin: 0; background: #0b0e14; color: #e6e1cf; font: 16px/1.6 'Poppins', system-ui, sans-serif; }
main { max-width: 1200px; margin: 0 auto; padding: 2rem 1rem 4rem; }
a { color: #59c2ff; text-decoration: none; }
a:hover { text-decoration: underline; }
h1 { font-size: 1.6rem; font-weight: 600; margin: 0 0 .25rem; }
h2 { font-size: 1.2rem; font-weight: 600; margin: 2.5rem 0 .75rem; padding-bottom: .4rem; border-bottom: 1px solid #252b37; }
h2 small, .note { color: #7b8794; font-weight: normal; }
nav { display: flex; flex-wrap: wrap; gap: .4rem 1rem; margin: 1rem 0; }
.diagram { overflow: auto; background: #0b0e14; border: 1px solid #252b37; border-radius: 8px; padding: 1rem; }
.diagram svg { display: block; max-width: none; height: auto; }
.legend { list-style: none; margin: 1rem 0 0; padding: 0; color: #7b8794; font-size: .9rem; }
.legend .mark { width: 44px; text-align: center; }
.legend li { display: flex; align-items: center; gap: .75rem; margin: .3rem 0; }
code { font-family: 'JetBrainsMono Nerd Font', ui-monospace, monospace; background: #1a1f29; border-radius: 4px; padding: 0 .3em; font-size: .9em; }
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

/// Writes `index.html` in `out_dir`, with a section per crate.
pub(crate) fn write_index(out_dir: &Path, entries: &[Entry]) -> Result<(), Error> {
    let mut html = String::from("<!doctype html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str("<title>Type diagrams</title>\n");
    html.push_str(&format!("<style>\n{STYLE}</style>\n</head>\n<body>\n<main>\n"));
    html.push_str("<h1>Type diagrams</h1>\n");
    html.push_str("<p class=\"note\">The public structs, enums, traits and type aliases of each library, grouped by module. A row is a field, a variant or a method.</p>\n");
    html.push_str(LEGEND);

    html.push_str("<nav>\n");
    for entry in entries {
        html.push_str(&format!("<a href=\"#{0}\">{0}</a>\n", entry.name));
    }
    html.push_str("</nav>\n");

    for entry in entries {
        let path = out_dir.join(&entry.file);
        let svg = fs::read_to_string(&path).map_err(|source| Error::io(&path, source))?;

        html.push_str(&format!(
            "<section id=\"{name}\">\n<h2>{name} <small>{types} types, {arrows} arrows</small></h2>\n<div class=\"diagram\">{svg}</div>\n</section>\n",
            name = entry.name,
            types = entry.type_count,
            arrows = entry.arrow_count,
            svg = markup(&svg)
        ));
    }

    html.push_str("</main>\n</body>\n</html>\n");

    let path = out_dir.join("index.html");
    fs::write(&path, html).map_err(|source| Error::io(&path, source))
}

/// The `<svg>` element of a Graphviz file, without the XML prolog and doctype that come before it,
/// so it can sit inside the page. Inline, the page's web fonts apply to it and its links work;
/// in an `<img>` neither would.
pub(crate) fn markup(svg: &str) -> &str {
    svg.find("<svg").map_or(svg, |start| &svg[start..])
}
