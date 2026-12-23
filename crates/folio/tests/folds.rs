//! Section folds on the folds fixture: every section is a `details` open in the markup, `start: closed` only marks
//! it for the script, a tab may list its sections, and `contents: true` without a section fails the check.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/folds")
}

fn html() -> String {
    let input = folio_load::load(&fixture()).unwrap();
    folio_render::render(&input).unwrap()
}

#[test]
fn every_section_is_an_open_details_with_its_heading_in_the_summary() {
    let page = html();
    // six sections in two languages
    assert_eq!(page.matches(r#"<details class="fold" id="sec-"#).count(), 12);
    assert!(page.contains(r#"<details class="fold" id="sec-1-en" open><summary>"#));
    assert!(page.contains(r#"<details class="fold" id="sec-2-en" open data-start="closed"><summary>"#));
    // 2, 3 and 5 start closed, in two languages
    assert_eq!(page.matches(r#"data-start="closed""#).count(), 6);
}

#[test]
fn the_contents_list_links_to_each_fold_in_each_language() {
    let page = html();
    assert_eq!(page.matches(r#"<nav class="contents""#).count(), 2);
    for lang in ["en", "uk"] {
        for n in 1..=5 {
            assert!(page.contains(&format!("<a href=\"#sec-{n}-{lang}\">")), "{n} {lang}");
        }
    }
    // the second tab has no contents list
    assert!(!page.contains("href=\"#sec-6-"));
}

#[test]
fn fold_buttons_and_tab_buttons_start_hidden() {
    let page = html();
    assert!(page.contains(r#"<div class="foldbar" hidden>"#));
    assert!(page.contains(r#"<div class="tabtools" hidden>"#));
}

#[test]
fn contents_on_a_tab_without_a_section_fails_the_check() {
    let mut input = folio_load::load(&fixture()).unwrap();
    assert!(folio_core::validate(&input).is_ok());
    input.spec.tabs[0].blocks.clear();
    let found = folio_core::validate(&input).unwrap_err();
    assert!(
        found
            .iter()
            .any(|f| f.message.contains("contents: true needs a section")),
        "{found:?}"
    );
}
