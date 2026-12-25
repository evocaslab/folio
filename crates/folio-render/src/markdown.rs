//! Markdown to HTML with `pulldown-cmark` (`CommonMark` plus tables). Raw HTML in a source is escaped, not passed on.
//!
//! Body cells of a table carry the text of their column head as `data-label`: on a narrow screen the page CSS stacks
//! the cells and shows that label above each one (WCAG 1.4.10 reflow, no horizontal scroll).
//!
//! A line that is only `{.filter}`, `{.sort}` or `{.filter .sort}` right before a table or list wraps it in a `div`
//! with `data-filter` / `data-sort`; the page script adds the filter box and the sort controls to such a block. The
//! markup alone is the plain table or list.

use std::fmt::Write as _;

use pulldown_cmark::{Alignment, CowStr, Event, Options, Parser, Tag, TagEnd, html};

use folio_core::i18n::{FALLBACK_CLOSE, FALLBACK_OPEN};

use crate::RenderError;
use crate::html::esc;

/// Render a Markdown string to an HTML fragment.
#[cfg(test)]
#[must_use]
pub fn to_html(md: &str) -> String {
    to_html_noted(md, "en", "").unwrap_or_default()
}

/// Render a Markdown string to an HTML fragment. A block between the i18n fallback marks
/// ([`folio_core::i18n::FALLBACK_OPEN`]) becomes a `div class="fallback" lang="en"` that starts with `note`, the
/// "not yet translated" of the page language `lang`; every other raw HTML is escaped.
pub fn to_html_noted(md: &str, lang: &str, note: &str) -> Result<String, RenderError> {
    let open = fallback_open(lang, note);
    let events = Parser::new_ext(md, Options::ENABLE_TABLES).map(|event| match event {
        Event::Html(raw) if raw.trim() == FALLBACK_OPEN => Event::Html(CowStr::from(open.clone())),
        Event::Html(raw) if raw.trim() == FALLBACK_CLOSE => Event::Html(CowStr::Borrowed("</div>")),
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        other => other,
    });
    let events = mark_blocks(events);
    for event in &events {
        if let Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) = event
            && !folio_core::urls::allowed_link(dest_url)
        {
            return Err(RenderError::UnsafeDestination);
        }
    }
    let mut out = String::with_capacity(md.len() * 2);
    html::push_html(&mut out, label_cells(events.into_iter()).into_iter());
    Ok(out)
}

/// The wrapper attributes a marker paragraph asks for, `None` when `text` is not a marker.
fn marker(text: &str) -> Option<&'static str> {
    let words = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (mut filter, mut sort) = (false, false);
    for word in words.split_whitespace() {
        match word {
            ".filter" => filter = true,
            ".sort" => sort = true,
            _ => return None,
        }
    }
    match (filter, sort) {
        (true, true) => Some("data-filter data-sort"),
        (true, false) => Some("data-filter"),
        (false, true) => Some("data-sort"),
        (false, false) => None,
    }
}

/// Replace a marker paragraph and wrap the table or list right after it in a `div` with the marker's attributes. A
/// marker with no table or list after it stays as text, so the author sees it.
fn mark_blocks<'a>(events: impl Iterator<Item = Event<'a>>) -> Vec<Event<'a>> {
    let mut events = events.peekable();
    let mut out = Vec::new();
    // where the open paragraph starts in `out`
    let mut paragraph = None;
    // nesting of tables and lists, and the depths that have a wrapper to close
    let mut depth = 0_usize;
    let mut wrapped = Vec::new();
    while let Some(event) = events.next() {
        match &event {
            Event::Start(Tag::Paragraph) => paragraph = Some(out.len()),
            Event::Start(Tag::Table(_) | Tag::List(_)) => depth += 1,
            Event::End(TagEnd::Table | TagEnd::List(_)) => {
                let close = wrapped.last() == Some(&depth);
                depth = depth.saturating_sub(1);
                if close {
                    wrapped.pop();
                    out.push(event);
                    out.push(Event::Html(CowStr::Borrowed("</div>\n")));
                    continue;
                }
            }
            Event::End(TagEnd::Paragraph) => {
                let next_is_block = matches!(events.peek(), Some(Event::Start(Tag::Table(_) | Tag::List(_))));
                if let Some(start) = paragraph.take()
                    && next_is_block
                    && let Some(attrs) =
                        paragraph_text(out.get(start + 1..).unwrap_or_default()).and_then(|t| marker(&t))
                {
                    out.truncate(start);
                    out.push(Event::Html(CowStr::from(format!("<div {attrs}>\n"))));
                    wrapped.push(depth + 1);
                    continue;
                }
            }
            _ => {}
        }
        out.push(event);
    }
    out
}

/// The text of a paragraph that holds nothing but text.
fn paragraph_text(inner: &[Event<'_>]) -> Option<String> {
    inner
        .iter()
        .map(|e| match e {
            Event::Text(t) => Some(t.as_ref()),
            _ => None,
        })
        .collect()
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
    fn unsafe_markdown_destinations_fail_rendering() {
        for md in [
            "[read](JaVaScRiPt:run)",
            "![alt](data:text/html,x)",
            "[go](java&#115;cript:run)",
        ] {
            assert_eq!(to_html_noted(md, "en", ""), Err(RenderError::UnsafeDestination));
        }
        assert!(to_html("[safe](../docs)").contains("../docs"));
    }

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
        let html = to_html_noted(&md, "uk", "Ще не перекладено").unwrap_or_default();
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
    fn a_marker_wraps_the_table_or_list_after_it() {
        for md in [
            "{.filter .sort}\n| A |\n| - |\n| 1 |\n",
            "{.sort .filter}\n\n| A |\n| - |\n| 1 |\n",
        ] {
            let html = to_html(md);
            assert!(html.starts_with("<div data-filter data-sort>\n<table>"), "{html}");
            assert!(html.contains("</table>\n</div>"), "{html}");
            assert!(!html.contains('{'), "{html}");
        }
        let html = to_html("{.filter}\n- a\n  - nested\n- b\n\nAfter.\n");
        assert!(html.starts_with("<div data-filter>\n<ul>"), "{html}");
        assert!(html.ends_with("</ul>\n</div>\n<p>After.</p>\n"), "{html}");
        let html = to_html("{.sort}\n1. a\n2. b\n");
        assert!(html.starts_with("<div data-sort>\n<ol>"), "{html}");
    }

    #[test]
    fn a_marker_with_nothing_to_mark_stays_text() {
        for md in [
            "{.filter}\n\nText.\n",
            "{.other}\n| A |\n| - |\n| 1 |\n",
            "{}\n- a\n",
            "See {.sort}\n\n- a\n",
            "`{.sort}`\n\n- a\n",
        ] {
            let html = to_html(md);
            assert!(!html.contains("<div"), "{html}");
            assert!(html.contains('{'), "{html}");
        }
    }

    #[test]
    fn a_marked_table_keeps_alignment_and_labels() {
        let html = to_html("{.sort}\n| A |\n| :-: |\n| 1 |\n");
        assert!(html.contains(r#"<th style="text-align: center">A</th>"#), "{html}");
        assert!(
            html.contains(r#"<td data-label="A" style="text-align: center">1</td>"#),
            "{html}"
        );
    }

    #[test]
    fn labels_reset_per_table() {
        let html = to_html("| A |\n| - |\n| 1 |\n\n| B |\n| - |\n| 2 |\n");
        assert!(html.contains(r#"<td data-label="A">1</td>"#), "{html}");
        assert!(html.contains(r#"<td data-label="B">2</td>"#), "{html}");
    }
}
