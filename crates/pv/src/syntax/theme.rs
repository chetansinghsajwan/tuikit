//! The syntect theme built from the design tokens, so highlighting follows them.

use std::str::FromStr;
use syntect::highlighting::{
    Color as SColor, FontStyle, ScopeSelectors, StyleModifier, Theme as SynTheme, ThemeItem,
    ThemeSettings,
};
use ui::Theme;

/// A truecolor design token as a syntect color; other colors become white.
fn rgb(c: ui::theme::Hex) -> SColor {
    match c.0 {
        ratatui::style::Color::Rgb(r, g, b) => SColor { r, g, b, a: 255 },
        _ => SColor { r: 255, g: 255, b: 255, a: 255 },
    }
}

/// Build a syntect theme from the design tokens, so highlighting follows them.
pub(crate) fn syntax_theme(t: &Theme) -> SynTheme {
    let s = &t.colors.syntax;
    let plain = FontStyle::empty();
    let rules: &[(&str, ui::theme::Hex, FontStyle)] = &[
        ("comment", s.comment, plain),
        ("keyword, storage", s.keyword, plain),
        ("entity.name.function, support.function, meta.function-call", s.function, plain),
        ("string", s.string, plain),
        ("constant.numeric", s.number, plain),
        (
            "entity.name.type, entity.name.class, support.type, support.class, storage.type",
            s.type_,
            plain,
        ),
        ("constant, support.constant", s.constant, plain),
        ("variable", s.variable, plain),
        ("keyword.operator", s.operator, plain),
        // Markdown: headings, emphasis, code, links, lists and quotes.
        (
            "markup.heading, entity.name.section, punctuation.definition.heading",
            s.function,
            FontStyle::BOLD,
        ),
        ("markup.bold", s.constant, FontStyle::BOLD),
        ("markup.italic", s.variable, FontStyle::ITALIC),
        ("markup.raw, markup.inline.raw, markup.fenced_code, markup.raw.block", s.string, plain),
        (
            "markup.underline.link, string.other.link, meta.link, markup.underline",
            s.type_,
            FontStyle::UNDERLINE,
        ),
        (
            "punctuation.definition.list_item, punctuation.definition.list, markup.list punctuation",
            s.keyword,
            plain,
        ),
        ("markup.quote, punctuation.definition.blockquote", s.comment, plain),
    ];
    let scopes = rules
        .iter()
        .filter_map(|(sel, c, font)| {
            Some(ThemeItem {
                scope: ScopeSelectors::from_str(sel).ok()?,
                style: StyleModifier {
                    foreground: Some(rgb(*c)),
                    font_style: if font.is_empty() { None } else { Some(*font) },
                    ..Default::default()
                },
            })
        })
        .collect();
    SynTheme {
        settings: ThemeSettings { foreground: Some(rgb(t.colors.fg)), ..Default::default() },
        scopes,
        ..Default::default()
    }
}
