//! What the generated pages share: the palette of `docs/rustdoc.css`, the page frame and the text
//! escaping.

/// The look every page has: the palette of `docs/rustdoc.css`.
const BASE: &str = "\
:root { color-scheme: dark; }
body { margin: 0; background: #0b0e14; color: #e6e1cf; font: 16px/1.6 system-ui, sans-serif; }
main { max-width: 1200px; margin: 0 auto; padding: 2rem 1rem 4rem; }
a { color: #59c2ff; text-decoration: none; }
a:hover { text-decoration: underline; }
h1 { font-size: 1.6rem; font-weight: 600; margin: 0 0 .25rem; }
h2 { font-size: 1.2rem; font-weight: 600; margin: 2.5rem 0 .75rem; padding-bottom: .4rem; border-bottom: 1px solid #252b37; }
h2 small, .note { color: #7b8794; font-weight: normal; }
code { background: #1a1f29; border-radius: 4px; padding: 0 .3em; font-size: .9em; }
";

/// The start of a page called `title`: the doctype, the head with the shared style plus `extra`,
/// and the opening of `<main>`.
pub(crate) fn head(title: &str, extra: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>\n{}{extra}</style>\n</head>\n<body>\n<main>\n",
        escape(title),
        BASE
    )
}

/// The end of a page that `head` started.
pub(crate) const FOOT: &str = "</main>\n</body>\n</html>\n";

/// `text` safe inside HTML.
pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// `text` safe inside HTML, with each `` `span` `` of backticks as `<code>`: the way the crate docs
/// mark code.
pub(crate) fn inline_code(text: &str) -> String {
    escape(text)
        .split('`')
        .enumerate()
        .map(
            |(index, part)| {
                if index % 2 == 1 { format!("<code>{part}</code>") } else { part.to_string() }
            },
        )
        .collect()
}
