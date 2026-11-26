//! Markdown to HTML with `pulldown-cmark` (`CommonMark` plus tables). Raw HTML in a source is escaped, not passed on.
//!
//! Body cells of a table carry the text of their column head as `data-label`: on a narrow screen the page CSS stacks
//! the cells and shows that label above each one (WCAG 1.4.10 reflow, no horizontal scroll).

use std::fmt::Write as _;

use pulldown_cmark::{Alignment, CowStr, Event, Options, Parser, Tag, TagEnd, html};

use folio_core::i18n::{FALLBACK_CLOSE, FALLBACK_OPEN};

use crate::html::esc;

/// Render a Markdown string to an HTML fragment.
#[cfg(test)]
#[must_use]
pub fn to_html(md: &str) -> String {
    to_html_noted(md, "en", "")
}

/// Render a Markdown string to an HTML fragment. A block between the i18n fallback marks
/// ([`folio_core::i18n::FALLBACK_OPEN`]) becomes a `div class="fallback" lang="en"` that starts with `note`, the
/// "not yet translated" of the page language `lang`; every other raw HTML is escaped.
#[must_use]
pub fn to_html_noted(md: &str, lang: &str, note: &str) -> String {
    let open = fallback_open(lang, note);
    let events = Parser::new_ext(md, Options::ENABLE_TABLES).map(|event| match event {
        Event::Html(raw) if raw.trim() == FALLBACK_OPEN => Event::Html(CowStr::from(open.clone())),
        Event::Html(raw) if raw.trim() == FALLBACK_CLOSE => Event::Html(CowStr::Borrowed("</div>")),
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        other => other,
    });
    let mut out = String::with_capacity(md.len() * 2);
    html::push_html(&mut out, label_cells(events).into_iter());
    out
}

/// The start of a fallback block: English content under a note in the page language.
fn fallback_open(lang: &str, note: &str) -> String {
    format!(
        r#"<div class="fallback" lang="en"><p class="fallback-note" lang="{}">{}</p>"#,
        esc(lang),
        esc(note)
    )
}

/// The note after a section heading that falls back to English.
#[must_use]
pub fn fallback_note(lang: &str, note: &str) -> String {
    format!(r#"<p class="fallback-note" lang="{}">{}</p>"#, esc(lang), esc(note))
}

/// Replace each table body cell's start and end with raw `td` tags that carry `data-label` (the plain text of the
/// column head). Alignment is written the way `pulldown-cmark` writes it.
fn label_cells<'a>(events: impl Iterator<Item = Event<'a>>) -> Vec<Event<'a>> {
    let mut out = Vec::new();
    let mut aligns: Vec<Alignment> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut in_head = false;
    let mut col = 0usize;
    for event in events {
        match &event {
            Event::Start(Tag::Table(a)) => {
                aligns.clone_from(a);
                labels.clear();
            }
            Event::Start(Tag::TableHead) => in_head = true,
            Event::End(TagEnd::TableHead) => in_head = false,
            Event::Start(Tag::TableRow) => col = 0,
            Event::Start(Tag::TableCell) if in_head => labels.push(String::new()),
            Event::Text(t) | Event::Code(t) if in_head => {
                if let Some(last) = labels.last_mut() {
                    last.push_str(t);
                }
            }
            Event::Start(Tag::TableCell) => {
                let mut tag = String::from("<td");
                if let Some(label) = labels.get(col) {
                    let _ = write!(tag, r#" data-label="{}""#, esc(label.trim()));
                }
                tag.push_str(match aligns.get(col) {
                    Some(Alignment::Left) => r#" style="text-align: left">"#,
                    Some(Alignment::Center) => r#" style="text-align: center">"#,
                    Some(Alignment::Right) => r#" style="text-align: right">"#,
                    _ => ">",
                });
                col += 1;
                out.push(Event::Html(CowStr::from(tag)));
                continue;
            }
            Event::End(TagEnd::TableCell) if !in_head => {
                out.push(Event::Html(CowStr::Borrowed("</td>")));
                continue;
            }
            _ => {}
        }
        out.push(event);
    }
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

    #[test]
    fn a_fallback_block_is_wrapped_in_english_with_a_note() {
        let md = format!("Ціль.\n\n{FALLBACK_OPEN}\n\nStill *English*.\n\n{FALLBACK_CLOSE}\n\nКінець.\n");
        let html = to_html_noted(&md, "uk", "Ще не перекладено");
        assert!(
            html.contains(concat!(
                r#"<div class="fallback" lang="en"><p class="fallback-note" lang="uk">Ще не перекладено</p>"#,
                "\n<p>Still <em>English</em>.</p>\n</div>"
            )),
            "{html}"
        );
        assert!(!html.contains("folio-fallback"), "{html}");
        let own = to_html("<!--folio-fallback-->\n");
        assert!(own.contains("&lt;!--"), "an author's comment stays escaped: {own}");
    }

    #[test]
    fn body_cells_carry_their_column_head() {
        let html = to_html("| Role | `Hex` \"q\" |\n| - | :-: |\n| Paper | *x* |\n| Ink |\n");
        assert!(html.contains(r#"<td data-label="Role">Paper</td>"#), "{html}");
        assert!(
            html.contains(r#"<td data-label="Hex &quot;q&quot;" style="text-align: center"><em>x</em></td>"#),
            "{html}"
        );
        assert!(html.contains(r#"<td data-label="Role">Ink</td>"#), "{html}");
        assert!(html.contains("<th>Role</th>"), "{html}");
    }

    #[test]
    fn labels_reset_per_table() {
        let html = to_html("| A |\n| - |\n| 1 |\n\n| B |\n| - |\n| 2 |\n");
        assert!(html.contains(r#"<td data-label="A">1</td>"#), "{html}");
        assert!(html.contains(r#"<td data-label="B">2</td>"#), "{html}");
    }
}
