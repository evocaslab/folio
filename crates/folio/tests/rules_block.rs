//! The `rules` block: a rules reference built from a checker's `rule-catalogue/1` export. Every text is escaped, each
//! rule id is one anchor, a changed export makes the committed page stale, and an export folio does not understand is
//! an error that writes nothing.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rules")
}

/// A copy of the fixture's sources (no built page).
fn copy(name: &str) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rules-{name}"));
    let _ = fs::remove_dir_all(&dst);
    fs::create_dir_all(&dst).unwrap();
    for file in ["overview.yaml", "OVERVIEW.md", "OVERVIEW.uk.md", "rules.json"] {
        fs::copy(fixture().join(file), dst.join(file)).unwrap();
    }
    dst
}

fn replace(dir: &Path, file: &str, from: &str, to: &str) {
    let path = dir.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} no longer contains {from:?}");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
}

fn folio(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(args)
        .arg(dir)
        .env("SOURCE_DATE_EPOCH", "0")
        .output()
        .unwrap()
}

fn said(out: &Output) -> String {
    [&out.stdout, &out.stderr]
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .concat()
}

fn built(dir: &Path) -> String {
    let out = folio(&["build"], dir);
    assert!(out.status.success(), "{}", said(&out));
    fs::read_to_string(dir.join("overview.html")).unwrap()
}

/// The HTML of one rule's entry.
fn entry<'a>(html: &'a str, id: &str) -> &'a str {
    let start = format!(r#"<article class="card rule" id="rule-{id}""#);
    assert!(html.contains(&start), "no entry for {id}");
    let (_, after) = html.split_once(&start).unwrap();
    after.split_once("</article>").unwrap().0
}

const IDS: [&str; 3] = ["pebble-without-label", "pile-without-owner", "round-pebble"];

#[test]
fn every_rule_has_one_anchor_and_a_line_in_the_index() {
    let html = built(&copy("anchors"));
    let (_, index) = html.split_once(r#"<nav class="rule-index""#).unwrap();
    let index = index.split_once("</nav>").unwrap().0;
    for id in IDS {
        assert_eq!(html.matches(&format!(r#"id="rule-{id}""#)).count(), 1, "{id}");
        assert!(index.contains(&format!("href=\"#rule-{id}\"")), "{id}");
    }
    assert!(html.contains("pebblelint") && html.contains("0.4.0"));
}

#[test]
fn an_entry_shows_the_fields_of_its_rule() {
    let html = built(&copy("fields"));
    let one = entry(&html, "pebble-without-label");
    for want in [
        "A pebble has no label",
        "line with no name after it",
        "cannot be found again",
        "Name the pebble after its stone.",
        "Safe fix",
        r#"<a href="https://example.invalid/pebbles?a=1&amp;b=2">"#,
        "pebble granite",
        "piles/**",
        "only the sorted piles are named",
        "piles/old/*",
        "kept as found",
        "2026-01-02",
        "max-length",
        "0.1.0",
    ] {
        assert!(one.contains(want), "{want:?} missing in: {one}");
    }
    let tree = entry(&html, "pile-without-owner");
    for want in [
        "Unsafe fix",
        "7 of 9 lost piles had no owner",
        "pile/OWNER",
        "pile/a.pebble",
        "<code>check</code>",
    ] {
        assert!(tree.contains(want), "{want:?} missing in: {tree}");
    }
    let off = entry(&html, "round-pebble");
    for want in ["No fix", ">Off<", "this yard keeps only river stones", "Judgment"] {
        assert!(off.contains(want), "{want:?} missing in: {off}");
    }
    assert!(html.contains("gravel-weigher") && html.contains("the scale is being repaired"));
}

#[test]
fn every_text_of_the_export_is_escaped_and_the_page_passes_check() {
    let dir = copy("escape");
    replace(
        &dir,
        "rules.json",
        "A pebble has no label",
        "<img src=x onerror=alert(1)>",
    );
    let html = built(&dir);
    assert!(!html.contains("<img"), "markup from the export reached the page");
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(html.contains("&lt;later&gt;") && html.contains("the &lt;night&gt; shift"));
    // `[[pile]]` in an example is the example's own text, not a glossary marker
    assert!(html.contains("&#91;&#91;pile]]"));
    // a web address in a rule's prose or basis is text, not something the offline page fetches
    let out = folio(&["check"], &dir);
    assert!(out.status.success(), "{}", said(&out));
}

#[test]
fn a_changed_export_makes_the_built_page_stale() {
    let dir = copy("stale");
    built(&dir);
    assert!(folio(&["build", "--check"], &dir).status.success());
    // `weight` alone: every field of a rule is on the page, so no change of the export goes unseen
    replace(&dir, "rules.json", r#""weight": 60"#, r#""weight": 61"#);
    let out = folio(&["build", "--check"], &dir);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(said(&out).contains("stale"), "{}", said(&out));
    let out = folio(&["check"], &dir);
    assert!(!out.status.success());
    assert!(said(&out).contains("output-stale"), "{}", said(&out));
}

#[test]
fn an_export_folio_does_not_understand_writes_nothing() {
    for (name, from, to, want) in [
        ("schema", "rule-catalogue/1", "rule-catalogue/2", "rule-catalogue/2"),
        (
            "unknown",
            r#""weight": 30,"#,
            r#""weight": 30, "colour": "red","#,
            "colour",
        ),
        ("missing", r#""fix": "Add an OWNER file.","#, "", "fix"),
        ("kind", r#""autofix": "unsafe""#, r#""autofix": "maybe""#, "maybe"),
        ("weight", r#""weight": 30"#, r#""weight": 101"#, "weight"),
        ("id", "pile-without-owner", "Pile Owner", "Pile Owner"),
        (
            "twice",
            r#""id": "round-pebble""#,
            r#""id": "pile-without-owner""#,
            "used twice",
        ),
        (
            "no-reason",
            r#""on": false,
      "reason": "this yard keeps only river stones""#,
            r#""on": false"#,
            "reason",
        ),
        (
            "basis",
            r#"{"kind": "judgment"}"#,
            r#"{"kind": "judgment", "detail": "x"}"#,
            "detail",
        ),
        ("example", r#"{"text": "pebble marble\n"}"#, r#"{"files": {}}"#, "args"),
        ("null", r#""added": "2026-01-02""#, r#""added": null"#, "null"),
        ("empty-paths", r#"["piles/**"]"#, "[]", "paths"),
        ("not-json", r#""schema": "#, r#""schema" "#, "rules.json"),
    ] {
        let dir = copy(name);
        replace(&dir, "rules.json", from, to);
        let out = folio(&["build"], &dir);
        assert!(!out.status.success(), "{name}: built");
        let text = said(&out);
        assert!(text.contains(want) && text.contains("rules.json"), "{name}: {text}");
        assert!(!dir.join("overview.html").exists(), "{name}: a page was written");
        let out = folio(&["check"], &dir);
        assert!(
            !out.status.success() && said(&out).contains("load "),
            "{name}: {}",
            said(&out)
        );
    }
}

#[test]
fn the_block_stands_once_and_outside_a_split() {
    let dir = copy("twice-block");
    replace(
        &dir,
        "overview.yaml",
        "      - rules: {from: rules.json}\n",
        "      - rules: {from: rules.json}\n      - rules: {from: rules.json}\n",
    );
    let out = folio(&["build"], &dir);
    assert!(
        !out.status.success() && said(&out).contains("more than one rules block"),
        "{}",
        said(&out)
    );
    let dir = copy("split-block");
    replace(
        &dir,
        "overview.yaml",
        "      - rules: {from: rules.json}\n",
        "      - lang_split:\n          - rules: {from: rules.json}\n",
    );
    let out = folio(&["build"], &dir);
    assert!(
        !out.status.success() && said(&out).contains("lang_split"),
        "{}",
        said(&out)
    );
}
