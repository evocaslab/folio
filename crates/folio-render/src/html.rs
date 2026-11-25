//! Escaping and the per-language wrappers.

use std::fmt::Write as _;

use folio_core::{Language, Text};

/// Escape text for HTML content and attribute values (quotes included, so one function serves both).
#[must_use]
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

/// The text of one language, escaped; empty when the language is missing (the checks reject that earlier).
#[must_use]
pub fn one(t: &Text, lang: &str) -> String {
    t.get(lang).map_or_else(String::new, |s| esc(s))
}

/// The text in every language as inline `span data-l` elements.
#[must_use]
pub fn spans(t: &Text, langs: &[Language]) -> String {
    let mut out = String::new();
    for l in langs {
        let _ = write!(
            out,
            r#"<span data-l="{0}" lang="{0}">{1}</span>"#,
            esc(&l.code),
            one(t, &l.code)
        );
    }
    out
}

/// The texts of all languages joined by ` / ` (for `aria-label` and `title`), escaped.
#[must_use]
pub fn slash(t: &Text, langs: &[Language]) -> String {
    let parts: Vec<&str> = langs
        .iter()
        .map(|l| t.get(&l.code).map_or("", String::as_str))
        .collect();
    esc(&parts.join(" / "))
}

/// `div data-l` per language around the HTML that `f` builds for it.
pub fn split(langs: &[Language], mut f: impl FnMut(&str) -> String) -> String {
    let mut out = String::new();
    for l in langs {
        let _ = write!(
            out,
            r#"<div data-l="{0}" lang="{0}">{1}</div>"#,
            esc(&l.code),
            f(&l.code)
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_and_quotes() {
        assert_eq!(esc(r#"<a href="x">'&"#), "&lt;a href=&quot;x&quot;&gt;&#x27;&amp;");
    }
}
