//! Slice 1 acceptance tests on the Mentalang fixture:
//! the page outline equals the one of the Python generator's `overview.html` (kept as the oracle), two builds give the
//! same bytes, the committed fixture output is current, and the page respects its first budgets.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::path::{Path, PathBuf};

use scraper::{ElementRef, Html, Selector};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mentalang")
}

fn build() -> String {
    let mut input = folio_load::load(&fixture()).unwrap();
    // as `folio check` does: the last commit depends on the checkout (a shallow CI clone answers with its HEAD)
    let committed = std::fs::read_to_string(fixture().join("overview.html")).unwrap();
    input
        .mark
        .carry_provenance(&folio_core::Mark::from_page(&committed).unwrap());
    folio_core::validate(&input).unwrap();
    folio_render::render(&input).unwrap()
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn attr<'a>(el: &ElementRef<'a>, name: &str) -> &'a str {
    el.value().attr(name).unwrap_or("")
}

/// `lang: text` lines of an element: one per inner `data-l` span, else one for the nearest `data-l` ancestor.
fn texts(el: &ElementRef<'_>) -> Vec<String> {
    let spans: Vec<String> = el
        .descendants()
        .filter_map(ElementRef::wrap)
        .filter(|d| d.value().attr("data-l").is_some())
        .map(|d| format!("{}: {}", attr(&d, "data-l"), squash(&d.text().collect::<String>())))
        .collect();
    if !spans.is_empty() {
        return spans;
    }
    let lang = el
        .ancestors()
        .filter_map(ElementRef::wrap)
        .find_map(|a| a.value().attr("data-l"))
        .unwrap_or("-");
    vec![format!("{lang}: {}", squash(&el.text().collect::<String>()))]
}

/// Landmarks, tabs and panels (ids, order), headings (level, language, text), in document order.
fn outline(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let body = Selector::parse("body").unwrap();
    let root = doc.select(&body).next().unwrap();
    let mut out = Vec::new();
    for el in root.descendants().filter_map(ElementRef::wrap) {
        let tag = el.value().name();
        let role = attr(&el, "role");
        match tag {
            "header" | "main" | "footer" => out.push(format!("landmark {tag}")),
            "a" if attr(&el, "class") == "skip" => out.push(format!("skip -> {}", attr(&el, "href"))),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                out.extend(texts(&el).into_iter().map(|t| format!("{tag} {t}")));
            }
            _ if role == "tablist" => out.push("tablist".to_owned()),
            _ if role == "tab" => {
                out.push(format!(
                    "tab id={} controls={}",
                    attr(&el, "id"),
                    attr(&el, "aria-controls")
                ));
                out.extend(texts(&el).into_iter().map(|t| format!("  label {t}")));
            }
            _ if role == "tabpanel" => out.push(format!(
                "panel id={} labelledby={} title={}",
                attr(&el, "id"),
                attr(&el, "aria-labelledby"),
                attr(&el, "data-title")
            )),
            _ => {}
        }
    }
    out
}

/// Where folio deliberately differs from the Python page, found by axe in the browser tests (slice 6): the wordmark is
/// the page's `h1` (best-practice `page-has-heading-one`), and the lead card heading under a panel's `h2` is an `h3`,
/// not an `h4` (`heading-order`).
fn with_accessibility_fixes(oracle: Vec<String>) -> Vec<String> {
    const LEAD_HEADINGS: [&str; 3] = [
        "uk: Коротко, у п'яти рядках",
        "en: In five lines",
        "ru: Коротко, в пяти строках",
    ];
    let mut out = Vec::with_capacity(oracle.len() + 1);
    for line in oracle {
        let lead = line.strip_prefix("h4 ").filter(|rest| LEAD_HEADINGS.contains(rest));
        out.push(lead.map_or_else(|| line.clone(), |rest| format!("h3 {rest}")));
        if line == "landmark header" {
            out.push("h1 -: Mentalang".to_owned());
        }
    }
    out
}

#[test]
fn outline_equals_the_python_generators_page() {
    let oracle = std::fs::read_to_string(fixture().join("oracle/overview.html")).unwrap();
    let expected = with_accessibility_fixes(outline(&oracle));
    assert!(
        expected.len() > 60,
        "the oracle outline looks empty: {} lines",
        expected.len()
    );
    let actual = outline(&build());
    assert_eq!(actual.join("\n"), expected.join("\n"));
}

#[test]
fn two_builds_give_the_same_bytes() {
    assert_eq!(build().as_bytes(), build().as_bytes());
}

#[test]
fn committed_fixture_output_is_current() {
    let committed = std::fs::read_to_string(fixture().join("overview.html")).unwrap();
    assert!(
        committed == build(),
        "fixtures/mentalang/overview.html is stale: run `cargo run -- build fixtures/mentalang`"
    );
}

#[test]
fn page_stays_within_its_size_budget() {
    const BUDGET_BYTES: usize = 400 * 1024;
    let size = build().len();
    assert!(size <= BUDGET_BYTES, "page is {size} bytes, budget {BUDGET_BYTES}");
}

#[test]
fn page_has_no_network_references_outside_links() {
    let html = build();
    let doc = Html::parse_document(&html);
    let skip = Selector::parse("style, script, a").unwrap();
    let skipped: Vec<String> = doc.select(&skip).map(|e| e.html()).collect();
    let mut rest = html;
    for s in &skipped {
        rest = rest.replace(s, "");
    }
    assert!(
        !rest.contains("http://") && !rest.contains("https://"),
        "network reference in the page"
    );
}

#[test]
fn page_has_no_inline_event_handlers_or_external_resources() {
    let html = build();
    for needle in [" onclick=", " onload=", "<link ", "<img ", "src=\"http"] {
        assert!(!html.contains(needle), "unexpected {needle:?}");
    }
}
