//! Markdown to HTML with `pulldown-cmark` (`CommonMark` plus tables). Raw HTML in a source is escaped, not passed on.

use pulldown_cmark::{Event, Options, Parser, html};

/// Render a Markdown string to an HTML fragment.
#[must_use]
pub fn to_html(md: &str) -> String {
    let parser = Parser::new_ext(md, Options::ENABLE_TABLES).map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        other => other,
    });
    let mut out = String::with_capacity(md.len() * 2);
    html::push_html(&mut out, parser);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_paragraph_and_table() {
        let html = to_html("Hello *you*\n\n| A | B |\n| - | - |\n| 1 | 2 |\n");
        assert!(html.contains("<p>Hello <em>you</em></p>"));
        assert!(html.contains("<table>"));
    }

    #[test]
    fn raw_html_is_escaped() {
        let html = to_html("<script>alert(1)</script>\n");
        assert!(!html.contains("<script>"));
    }
}
