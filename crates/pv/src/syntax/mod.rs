//! Syntax highlighting: the one place that turns code into styled pieces, for the file preview, the
//! diff, Markdown code blocks and callers that draw their own rows.

mod theme;

use ratatui::style::{Color, Modifier, Style};
use std::path::Path;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Style as SynStyle};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

pub(crate) use theme::syntax_theme;

/// What a tab is drawn as, so columns line up whatever the terminal tab stops are.
pub(crate) const TAB: &str = "    ";

/// The syntax definitions, loaded once (they are big).
pub(crate) fn syntax_set() -> &'static SyntaxSet {
    static SET: std::sync::OnceLock<SyntaxSet> = std::sync::OnceLock::new();
    SET.get_or_init(two_face::syntax::extra_newlines)
}

/// The syntax of the file `path` whose text starts with `first_line`: by name, by extension, by the
/// first line, else plain text.
pub(crate) fn syntax_of(path: &Path, first_line: Option<&str>) -> &'static SyntaxReference {
    let syntaxes = syntax_set();
    // `flake.lock` is JSON whatever its extension says.
    let by_name = if path.file_name().is_some_and(|n| n == "flake.lock") {
        syntaxes.find_syntax_by_name("JSON")
    } else {
        None
    };
    by_name
        .or_else(|| syntaxes.find_syntax_for_file(path).ok().flatten())
        .or_else(|| first_line.and_then(|l| syntaxes.find_syntax_by_first_line(l)))
        .unwrap_or_else(|| syntaxes.find_syntax_plain_text())
}

/// The terminal style of a highlighted piece.
pub(crate) fn style_of(st: &SynStyle) -> Style {
    let fg = st.foreground;
    let mut style = Style::new().fg(Color::Rgb(fg.r, fg.g, fg.b));
    if st.font_style.contains(FontStyle::BOLD) {
        style = style.add_modifier(Modifier::BOLD);
    }
    if st.font_style.contains(FontStyle::ITALIC) {
        style = style.add_modifier(Modifier::ITALIC);
    }
    if st.font_style.contains(FontStyle::UNDERLINE) {
        style = style.add_modifier(Modifier::UNDERLINED);
    }
    style
}

/// `code` highlighted as the language `lang` (a name or an extension; plain when unknown), by line.
pub(crate) fn highlight_code(
    code: &str,
    lang: &str,
    cx: &ui::Context,
) -> Vec<Vec<(Style, String)>> {
    let syntaxes = syntax_set();
    let syntax =
        syntaxes.find_syntax_by_token(lang).unwrap_or_else(|| syntaxes.find_syntax_plain_text());
    let theme = syntax_theme(cx.theme);
    let mut highlighter = HighlightLines::new(syntax, &theme);
    LinesWithEndings::from(code)
        .map(|line| {
            highlighter
                .highlight_line(line, syntaxes)
                .unwrap_or_default()
                .into_iter()
                .map(|(st, piece)| {
                    (style_of(&st), piece.trim_end_matches(['\n', '\r']).replace('\t', TAB))
                })
                .collect()
        })
        .collect()
}

/// One line of `code` highlighted as the language `lang` (a name or an extension), as styled pieces.
pub fn highlight_line(code: &str, lang: &str, cx: &ui::Context) -> Vec<(Style, String)> {
    highlight_code(code, lang, cx).into_iter().next().unwrap_or_default()
}
