//! Slice 3 goldens: insta snapshots of the Zorblat fixture page, so any change to the text, the Markdown rendering
//! or the interface strings shows as a reviewable snapshot diff (`cargo insta review`, or `INSTA_UPDATE=always`).
//!
//! The snapshot is the page body without the embedded script, one block element per line; the CSS and JS are assets
//! with their own byte check (`folio build --check`).

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/zorblat")
}

fn page() -> String {
    let mut input = folio_load::load(&fixture()).unwrap();
    // the commit and the spec path change with the checkout; the snapshots keep the empty mark
    input.mark = folio_core::Mark::default();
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
fn a_fourth_language_is_hidden_while_another_is_chosen() {
    let mut input = folio_load::load(&fixture()).unwrap();
    let mut extra = input.spec.languages[0].clone();
    "de".clone_into(&mut extra.code);
    input.spec.languages.push(extra);
    let english = input.sources["en"].clone();
    input.sources.insert("de".to_owned(), english);
    let html = folio_render::render(&input).unwrap();
    assert!(html.contains(r#":root[lang="de"] [data-l]:not([data-l="de"])"#));
}

#[test]
fn page_body_matches_snapshot() {
    let html = page();
    insta::assert_snapshot!("zorblat_body", lines(&between(&html, "<body>", "<script>")));
}

#[test]
fn page_head_matches_snapshot() {
    let html = page();
    let head = between(&html, "<!doctype html>", "<style>");
    // the script hashes change with every edit of a script: `the_policy_allows_exactly_the_inline_scripts` checks them
    let head = head
        .split('\'')
        .map(|part| {
            if part.starts_with("sha256-") {
                "sha256-..."
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("'");
    insta::assert_snapshot!("zorblat_head", head);
}

#[test]
fn the_policy_allows_exactly_the_inline_scripts() {
    use base64::Engine as _;
    use sha2::{Digest as _, Sha256};

    let of = |script: &str| base64::engine::general_purpose::STANDARD.encode(Sha256::digest(script.as_bytes()));

    let html = page();
    let (_, csp) = html.split_once(r#"Content-Security-Policy" content=""#).unwrap();
    let (csp, _) = csp.split_once('"').unwrap();
    let script_src = csp
        .split(';')
        .map(str::trim)
        .find_map(|d| d.strip_prefix("script-src "))
        .unwrap();
    assert!(!script_src.contains("unsafe"), "{script_src}");
    let want: Vec<String> = html
        .split("<script>")
        .skip(1)
        .map(|s| format!("'sha256-{}'", of(s.split_once("</script>").unwrap().0)))
        .collect();
    assert_eq!(want.len(), 2);
    assert_eq!(script_src, want.join(" "));
    // no event handler attribute, which the policy would block
    let doc = scraper::Html::parse_document(&html);
    let all = scraper::Selector::parse("*").unwrap();
    assert!(
        doc.select(&all)
            .all(|e| e.value().attrs().all(|(name, _)| !name.starts_with("on")))
    );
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
