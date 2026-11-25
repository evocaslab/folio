//! Slice 3 goldens: insta snapshots of the Mentalang fixture page, so any change to the text, the Markdown rendering
//! or the interface strings shows as a reviewable snapshot diff (`cargo insta review`, or `INSTA_UPDATE=always`).
//!
//! The snapshot is the page body without the embedded script, one block element per line; the CSS and JS are assets
//! with their own byte check (`folio build --check`).

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mentalang")
}

fn page() -> String {
    let input = folio_load::load(&fixture()).unwrap();
    folio_core::validate(&input).unwrap();
    folio_render::render(&input).unwrap()
}

/// The part of `html` from `start` up to (not including) `end`.
fn between(html: &str, start: &str, end: &str) -> String {
    let (_, after) = html.split_once(start).unwrap();
    let (inner, _) = after.split_once(end).unwrap();
    format!("{start}{inner}")
}

/// One block-level opening tag per line, so a text change shows as a small diff.
fn lines(html: &str) -> String {
    const BREAK_BEFORE: [&str; 17] = [
        "header", "main", "footer", "section", "div", "h1", "h2", "h3", "h4", "h5", "h6", "p", "ul", "li", "table",
        "tr", "button",
    ];
    let mut out = String::with_capacity(html.len() + html.len() / 8);
    for (k, piece) in html.split('<').enumerate() {
        if k > 0 {
            let opens_block = BREAK_BEFORE
                .iter()
                .any(|t| piece.strip_prefix(t).is_some_and(|r| r.starts_with(['>', ' '])));
            if opens_block && !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push('<');
        }
        out.push_str(piece);
    }
    out.lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn page_body_matches_snapshot() {
    let html = page();
    insta::assert_snapshot!("mentalang_body", lines(&between(&html, "<body>", "<script>")));
}

#[test]
fn page_head_matches_snapshot() {
    let html = page();
    let head = between(&html, "<!doctype html>", "<style>");
    insta::assert_snapshot!("mentalang_head", head);
}

#[test]
fn every_language_has_its_interface_text() {
    let html = page();
    for want in [
        r#"<span data-l="uk" lang="uk">Перейти до змісту</span>"#,
        r#"<span data-l="en" lang="en">Skip to content</span>"#,
        r#"<span data-l="ru" lang="ru">Перейти к содержимому</span>"#,
        r#"aria-label="Мова / Language / Язык""#,
        r#"aria-label="Друк / Print / Печать""#,
    ] {
        assert!(html.contains(want), "missing {want}");
    }
}

#[test]
fn table_body_cells_are_labelled_in_each_language() {
    let html = page();
    for want in [r#"<td data-label="Роль">"#, r#"<td data-label="Decision">"#] {
        assert!(html.contains(want), "missing {want}");
    }
    let doc = scraper::Html::parse_document(&html);
    let td = scraper::Selector::parse("tbody td").unwrap();
    let unlabelled = doc
        .select(&td)
        .filter(|c| c.value().attr("data-label").is_none())
        .count();
    assert_eq!(unlabelled, 0, "every table body cell carries data-label");
}
