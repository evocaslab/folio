//! Slice 5 acceptance tests: `folio check` on the committed fixtures finds nothing, and each rule has a fixture
//! variant that fails it and one that passes; `--format json` prints one `{code, path, message, schema_version}`
//! object per line; `agent-help` names the commands and the JSON contract.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let to = dst.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &to);
        } else {
            fs::copy(&path, &to).unwrap();
        }
    }
}

/// A copy of the composite fixture with `from` replaced by `to` in `file`.
fn variant(name: &str, file: &str, from: &str, to: &str) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("check-{name}"));
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&fixtures().join("composite"), &dst);
    let path = dst.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} no longer contains {from:?}");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
    dst
}

fn run(dir: &Path, json: bool) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_folio"));
    cmd.arg("check");
    if json {
        cmd.args(["--format", "json"]);
    }
    cmd.arg(dir).output().unwrap()
}

/// The findings as JSON objects; asserts every line is one `{code, path, message, schema_version}` object and the
/// exit code fits.
fn findings(dir: &Path) -> Vec<Value> {
    let out = run(dir, true);
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    for f in &lines {
        let obj = f.as_object().unwrap();
        let keys: Vec<&str> = obj.keys().map(String::as_str).collect();
        assert_eq!(keys, ["code", "message", "path", "schema_version"], "{f}");
        assert_eq!(f["schema_version"], 1, "{f}");
        assert!(
            obj.iter()
                .filter(|(k, _)| *k != "schema_version")
                .all(|(_, v)| v.is_string()),
            "{f}"
        );
    }
    assert_eq!(
        out.status.success(),
        lines.is_empty(),
        "exit code does not match the findings"
    );
    lines
}

fn codes(dir: &Path) -> Vec<String> {
    findings(dir)
        .iter()
        .map(|f| f["code"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn committed_fixtures_pass_every_check() {
    for name in ["zorblat", "composite"] {
        assert_passes(name);
    }
    assert_passes("minimal");
    assert_passes("charts");
}

fn assert_passes(name: &str) {
    let dir = fixtures().join(name);
    assert_eq!(findings(&dir), Vec::<Value>::new(), "{name}");
    let text = run(&dir, false);
    assert!(text.status.success());
    assert!(String::from_utf8_lossy(&text.stdout).starts_with("ok: "));
}

/// A copy of the fixture `from` with `edit` applied to the text of `file`.
fn edited(name: &str, from: &str, file: &str, edit: impl FnOnce(String) -> String) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("check-{name}"));
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&fixtures().join(from), &dst);
    let path = dst.join(file);
    let text = fs::read_to_string(&path).unwrap();
    let new = edit(text.clone());
    assert_ne!(new, text, "{file} was not edited");
    fs::write(&path, new).unwrap();
    dst
}

#[test]
fn a_deny_pattern_reads_the_features_file() {
    let dir = edited("deny-features", "zorblat", "docs/features.json", |t| {
        t.replacen("not streaks", "not secretword streaks", 1)
    });
    let spec = dir.join("overview.yaml");
    let text = fs::read_to_string(&spec).unwrap();
    fs::write(
        &spec,
        format!("{text}check:\n  deny_patterns:\n    - {{pattern: secretword, why: private}}\n"),
    )
    .unwrap();
    let found = findings(&dir);
    assert!(
        found
            .iter()
            .any(|f| f["code"] == "deny-pattern" && f["path"].as_str().unwrap().starts_with("docs/features.json:")),
        "{found:?}"
    );
}

#[test]
fn chart_data_and_diagram_drawings_hold_no_item_references() {
    let data = edited("refs-data", "charts", "data/recall.csv", |t| {
        t.replacen("v5,paths,72", "Q-1,paths,72", 1)
    });
    let svg = edited("refs-svg", "diagrams", "diagrams/pickup.svg", |t| {
        t.replacen("</svg>", "<path d=\"M 10 20 Q-5 15 30 40\"/></svg>", 1)
    });
    for dir in [data, svg] {
        let found = codes(&dir);
        assert!(!found.contains(&"text-ref-unresolved".to_owned()), "{found:?}");
    }
}

#[test]
fn a_single_axis_bound_beyond_the_data_is_refused() {
    for (name, from, to) in [
        ("y-max", "unit: ms}", "unit: ms, max: 2}"),
        ("y-min", "unit: ms}", "unit: ms, min: 60}"),
        (
            "x-max",
            "label: {en: Input size, uk: Розмір входу}, unit: KB}",
            "label: {en: Input size, uk: Розмір входу}, unit: KB, max: 1}",
        ),
        (
            "x-min",
            "label: {en: Input size, uk: Розмір входу}, unit: KB}",
            "label: {en: Input size, uk: Розмір входу}, unit: KB, min: 500}",
        ),
    ] {
        let dir = edited(name, "charts", "overview.yaml", |t| t.replacen(from, to, 1));
        let found = findings(&dir);
        assert!(
            found
                .iter()
                .any(|f| f["code"] == "contract" && f["message"].as_str().unwrap().contains("beyond the data")),
            "{name}: {found:?}"
        );
    }
}

#[test]
fn a_row_with_a_blank_number_x_does_not_carry_the_axis_to_its_bound() {
    // the drawing skips the first row, so nothing it plots reaches y = 60
    let dir = edited("blank-x", "charts", "overview.yaml", |t| {
        t.replacen("{size: 10, ms: 4}", "{size: \"\", ms: 100}", 1)
            .replacen("unit: KB}", "unit: KB, type: number}", 1)
            .replacen("unit: ms}", "unit: ms, min: 60}", 1)
    });
    let found = findings(&dir);
    assert!(
        found
            .iter()
            .any(|f| f["code"] == "contract" && f["message"].as_str().unwrap().contains("beyond the data")),
        "{found:?}"
    );
}

#[test]
fn a_level_block_cannot_hold_another() {
    let dir = variant(
        "nested-level",
        "overview.yaml",
        "          - scientific:\n",
        "          - plain:\n            - scientific: []\n          - scientific:\n",
    );
    let found = findings(&dir);
    assert!(
        found
            .iter()
            .any(|f| f["code"] == "contract" && f["message"] == "plain and scientific blocks cannot be nested"),
        "{found:?}"
    );
}

#[test]
fn load_fails_on_a_broken_spec() {
    let dir = variant("load", "overview.yaml", "schema: 1", "schema: [1");
    assert_eq!(codes(&dir), ["load"]);
}

#[test]
fn every_missing_required_field_is_a_finding_of_the_same_run() {
    let dir = variant(
        "two-missing",
        "overview.yaml",
        "title: {en: \"Composite: fixture\"",
        "x-title: {en: \"Composite: fixture\"",
    );
    let path = dir.join("overview.yaml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replacen("sources:", "x-sources:", 1)).unwrap();
    let found: Vec<(String, String, String)> = findings(&dir)
        .iter()
        .map(|f| {
            let get = |k: &str| f[k].as_str().unwrap().to_owned();
            (get("code"), get("path"), get("message"))
        })
        .filter(|(_, _, m)| m != "unknown field")
        .collect();
    let missing = |path: &str| {
        (
            "contract".to_owned(),
            path.to_owned(),
            "missing required field".to_owned(),
        )
    };
    assert_eq!(found, [missing("title"), missing("sources")]);
    // `build` names them all too
    let out = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("build")
        .arg(&dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        stderr.contains("contract title") && stderr.contains("contract sources"),
        "{stderr}"
    );
}

#[test]
fn a_page_without_theme_and_ui_gets_the_defaults() {
    let page = fs::read_to_string(fixtures().join("minimal/overview.html")).unwrap();
    assert!(page.contains("--on-primary:#FFFFFF"), "built-in tokens");
    assert!(page.contains("Minimal overview, built with"), "footer from the name");
    assert!(page.contains("<code>folio build</code>"), "default command");
    let spec = fs::read_to_string(fixtures().join("minimal/overview.yaml")).unwrap();
    assert!(spec.lines().count() <= 15, "the copy source stays small");
}

#[test]
fn contract_fails_on_a_missing_language() {
    let dir = variant("contract", "overview.yaml", ", uk: Фрагменти включено напряму.}", "}");
    let found = findings(&dir);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["code"], "contract");
    assert_eq!(found[0]["path"], "tagline");
}

#[test]
fn id_duplicate_fails_when_a_fragment_is_included_twice() {
    let line = "      - include: {id: logo, sections: [logo-lockup]}";
    let dir = variant("id-dup", "overview.yaml", line, &format!("{line}\n{line}"));
    let codes = codes(&dir);
    assert!(codes.contains(&"id-duplicate".to_owned()), "{codes:?}");
}

const MD_LINE: &str = "The fixture for folio's `include` block.";

#[test]
fn link_unresolved_fails_on_a_link_to_a_missing_id_and_passes_on_a_real_one() {
    let bad = variant("link-bad", "OVERVIEW.md", MD_LINE, "See [the end](#nowhere).");
    assert!(codes(&bad).contains(&"link-unresolved".to_owned()));
    let good = variant("link-good", "OVERVIEW.md", MD_LINE, "See [the logo](#logo-lockup).");
    assert_eq!(codes(&good), ["output-stale"]);
}

#[test]
fn network_ref_fails_on_a_bare_address_and_passes_in_a_link_href() {
    let bad = variant("net-bad", "OVERVIEW.md", MD_LINE, "See https://example.org today.");
    let found = findings(&bad);
    let net: Vec<&Value> = found.iter().filter(|f| f["code"] == "network-ref").collect();
    assert_eq!(net.len(), 1, "{found:?}");
    assert!(net[0]["path"].as_str().unwrap().starts_with("overview.html:"));
    let good = variant(
        "net-good",
        "OVERVIEW.md",
        MD_LINE,
        "See [the site](https://example.org).",
    );
    assert_eq!(codes(&good), ["output-stale"]);
}

#[test]
fn theme_rules_read_the_theme_file_and_name_it() {
    let bad = variant("theme-bad", "tokens.css", "--muted:#45584C", "--muted:#AAAAAA");
    let found = findings(&bad);
    let theme: Vec<&Value> = found.iter().filter(|f| f["code"] == "theme-contrast").collect();
    assert_eq!(theme.len(), 1, "{found:?}");
    assert_eq!(theme[0]["path"], "tokens.css");
    assert!(
        theme[0]["message"]
            .as_str()
            .unwrap()
            .contains("--muted on --surface is 2.32:1"),
        "{found:?}"
    );
}

#[test]
fn size_budget_fails_over_the_budget_and_passes_within_it() {
    let bad = variant(
        "size-bad",
        "overview.yaml",
        "schema: 1\n",
        "schema: 1\ncheck: {max_bytes: 1000}\n",
    );
    assert_eq!(codes(&bad), ["size-budget", "output-stale"]);
    let good = variant(
        "size-good",
        "overview.yaml",
        "schema: 1\n",
        "schema: 1\ncheck: {max_bytes: 200000}\n",
    );
    // the page records the spec's hash, so any edit of the spec asks for a new build
    assert_eq!(codes(&good), ["output-stale"]);
}

#[test]
fn deny_pattern_fails_on_a_match_and_passes_without_one() {
    let deny =
        |pattern: &str| format!("schema: 1\ncheck:\n  deny_patterns:\n    - {{pattern: '{pattern}', why: test}}\n");
    let bad = variant("deny-bad", "overview.yaml", "schema: 1\n", &deny("фікстур(?!и)"));
    let found = only(&bad, "deny-pattern", &["output-stale"]);
    let paths: Vec<&str> = found
        .iter()
        .filter(|f| f["code"] == "deny-pattern")
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["title.uk"]);
    let in_md = variant("deny-md", "overview.yaml", "schema: 1\n", &deny("include. block"));
    let found = only(&in_md, "deny-pattern", &["output-stale"]);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0]["path"], "OVERVIEW.md:7");
    let good = variant(
        "deny-good",
        "overview.yaml",
        "schema: 1\n",
        &deny("nowhere-in-the-text"),
    );
    assert_eq!(codes(&good), ["output-stale"]);
}

/// Asserts `dir` has a finding of `code`, and that every finding is one of `code` plus `also`.
fn only(dir: &Path, code: &str, also: &[&str]) -> Vec<Value> {
    let found = findings(dir);
    assert!(found.iter().any(|f| f["code"] == code), "{found:?}");
    assert!(
        found
            .iter()
            .all(|f| f["code"] == code || also.iter().any(|a| f["code"] == *a)),
        "{found:?}"
    );
    found
}

/// A variant whose only finding is the stale page (its sources changed, so it was not rebuilt): no item rule fires.
fn passes_items(name: &str, file: &str, from: &str, to: &str) {
    assert_eq!(codes(&variant(name, file, from, to)), ["output-stale"], "{name}");
}

#[test]
fn item_id_form_fails_on_a_bad_id_and_passes_on_a_good_one() {
    let bad = variant("iid-bad", "overview.yaml", "id: Q-2", "id: Q-02");
    let found = only(&bad, "item-id-form", &["output-stale"]);
    assert!(
        found[0]["path"].as_str().unwrap().contains("questions[1] (id Q-02)"),
        "{found:?}"
    );
    let wrong_kind = variant("iid-kind", "overview.yaml", "id: Q-2", "id: D-4");
    only(&wrong_kind, "item-id-form", &["output-stale"]);
    passes_items("iid-good", "overview.yaml", "id: Q-2", "id: Q-3");
}

#[test]
fn item_id_duplicate_fails_on_a_repeated_id() {
    let bad = variant("idup-bad", "overview.yaml", "id: Q-2", "id: Q-1");
    // the page then holds id="Q-1" twice, which the page rule finds too
    only(&bad, "item-id-duplicate", &["id-duplicate", "output-stale"]);
}

#[test]
fn item_ref_unresolved_fails_on_a_missing_item_and_passes_on_a_real_one() {
    let sup = variant("iref-sup", "overview.yaml", "supersedes: D-2", "supersedes: D-9");
    let found = only(&sup, "item-ref-unresolved", &["link-unresolved", "output-stale"]);
    let paths: Vec<&str> = found
        .iter()
        .filter(|f| f["code"] == "item-ref-unresolved")
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    // D-9 names nothing, and D-2 is superseded but no decision names it any more
    assert_eq!(paths.len(), 2, "{found:?}");
    assert!(paths[0].ends_with("(id D-1).supersedes"), "{paths:?}");
    assert!(paths[1].ends_with("(id D-2)"), "{paths:?}");
    let blocks = variant("iref-blocks", "overview.yaml", "blocks: [D-3]", "blocks: [Q-1]");
    only(&blocks, "item-ref-unresolved", &["output-stale"]);
    passes_items("iref-good", "overview.yaml", "blocks: [D-3]", "blocks: [D-1]");
}

#[test]
fn question_answer_fails_on_a_missing_or_extra_answer() {
    let extra = variant("qa-extra", "overview.yaml", "status: answered", "status: open");
    let found = only(&extra, "question-answer", &["output-stale"]);
    assert!(
        found[0]["path"].as_str().unwrap().ends_with("(id Q-2).answer"),
        "{found:?}"
    );
    let missing = variant(
        "qa-missing",
        "overview.yaml",
        "            answer: {en: No; see D-1., uk: Ні; див. D-1.}\n",
        "",
    );
    only(&missing, "question-answer", &["output-stale"]);
    passes_items("qa-good", "overview.yaml", "status: open", "status: dropped");
}

#[test]
fn text_ref_unresolved_fails_in_markdown_and_item_texts_and_passes_on_a_real_item() {
    let md = variant("tref-md", "OVERVIEW.md", "inlines them: D-1.", "inlines them: D-7.");
    let found = only(&md, "text-ref-unresolved", &["output-stale"]);
    assert_eq!(found[0]["path"], "OVERVIEW.md:9");
    let item = variant("tref-item", "overview.yaml", "uk: Чекає на Q-1.", "uk: Чекає на Q-5.");
    let found = only(&item, "text-ref-unresolved", &["output-stale"]);
    assert!(
        found[0]["path"].as_str().unwrap().ends_with("(id D-3).text.uk"),
        "{found:?}"
    );
    passes_items("tref-good", "OVERVIEW.md", "inlines them: D-1.", "inlines them: D-3.");
}

#[test]
fn contract_fails_on_a_bad_decision_date_or_an_item_block_in_a_split() {
    let date = variant("date-bad", "overview.yaml", "date: 2026-10-01", "date: 2026-13-01");
    let found = findings(&date);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["code"], "contract");
    assert!(
        found[0]["path"].as_str().unwrap().ends_with("(id D-2).date"),
        "{found:?}"
    );
    let split = variant(
        "items-split",
        "overview.yaml",
        "          - section: {n: 1, level: 3}\n",
        "          - section: {n: 1, level: 3}\n          - questions: []\n",
    );
    assert_eq!(codes(&split), ["contract"]);
}

#[test]
fn item_links_point_at_the_cards() {
    let html = fs::read_to_string(fixtures().join("composite/overview.html")).unwrap();
    for id in ["D-1", "D-2", "D-3", "Q-1", "Q-2"] {
        assert!(
            html.contains(&format!(r#"<article class="card item" id="{id}">"#)),
            "{id}"
        );
    }
    // a reference in an item text becomes a link; in the Markdown it stays text
    assert!(html.contains(r##"Waits on <a href="#Q-1">Q-1</a>."##));
    assert!(html.contains(r#"<b><span data-l="en" lang="en">Replaces</span>"#));
}

#[test]
fn output_stale_fails_on_an_edited_page() {
    let dir = variant("stale", "overview.html", "</body>", "<!-- edited --></body>");
    assert_eq!(codes(&dir), ["output-stale"]);
}

#[test]
fn text_format_prints_code_path_and_message() {
    let dir = variant("text", "overview.html", "</body>", "<!-- edited --></body>");
    let out = run(&dir, false);
    assert!(!out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "output-stale overview.html: differs from what its sources build (run `folio build`)\n"
    );
}

#[test]
fn agent_help_names_every_command_and_the_json_contract() {
    let out = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("agent-help")
        .output()
        .unwrap();
    assert!(out.status.success());
    let page = String::from_utf8(out.stdout).unwrap();
    assert!(page.lines().count() < 150, "agent-help is over 150 lines");
    for word in [
        "folio build",
        "folio check",
        "folio schema",
        "folio i18n todo",
        "folio i18n set",
        "EXIT CODES",
        "schema_version",
    ] {
        assert!(page.contains(word), "agent-help does not name {word:?}");
    }
}

/// The finding messages of rule `code` in `dir`; warnings count (they carry a `warning` key).
fn messages(dir: &Path, code: &str) -> Vec<String> {
    String::from_utf8(run(dir, true).stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|f| f["code"] == code)
        .map(|f| f["message"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_marker_naming_no_entry_is_glossary_unknown_and_leaves_its_entry_unused() {
    let dir = variant(
        "gl-unknown",
        "overview.yaml",
        "[[iframe]] per fragment",
        "[[nope]] per fragment",
    );
    assert_eq!(messages(&dir, "glossary-unknown").len(), 1);
    // iframe is still linked in Ukrainian, so only English lacks it: a warning, not an error
    let unused = messages(&dir, "glossary-unused");
    assert_eq!(unused, ["is not linked in en"]);
}

#[test]
fn an_entry_linked_nowhere_is_glossary_unused() {
    let dir = variant(
        "gl-unused",
        "glossary.yaml",
        "    see: [fragment]\n",
        "    see: [fragment]\n  - id: spare\n    term: {en: Spare, uk: Запасний}\n    def: {en: Nothing uses it., uk: Ніщо його не вживає.}\n",
    );
    let found = findings(&dir);
    let unused: Vec<&Value> = found.iter().filter(|f| f["code"] == "glossary-unused").collect();
    assert_eq!(unused.len(), 1, "{found:?}");
    assert_eq!(unused[0]["path"], "glossary.spare");
}

#[test]
fn a_bad_see_and_a_repeated_term_are_glossary_entry_findings() {
    let dir = variant("gl-see", "glossary.yaml", "see: [iframe]", "see: [nope]");
    assert!(messages(&dir, "glossary-entry").iter().any(|m| m.contains("nope")));
    let dir = variant(
        "gl-dup",
        "glossary.yaml",
        "term: {en: iframe, uk: iframe}",
        "term: {en: Fragment, uk: iframe}",
    );
    assert!(
        messages(&dir, "glossary-entry")
            .iter()
            .any(|m| m.contains("also the term"))
    );
}

#[test]
fn a_second_glossary_block_is_a_contract_finding() {
    let dir = variant(
        "gl-two",
        "overview.yaml",
        "      - glossary: {from: glossary.yaml}\n",
        "      - glossary: {from: glossary.yaml}\n      - glossary: {from: glossary.yaml}\n",
    );
    assert!(
        messages(&dir, "contract")
            .iter()
            .any(|m| m.contains("more than one glossary"))
    );
}

#[test]
fn the_glossary_links_resolve_and_never_sit_inside_a_heading() {
    let page = fs::read_to_string(fixtures().join("composite/overview.html")).unwrap();
    assert!(page.contains(r##"class="gl" href="#g-en-fragment""##));
    assert!(page.contains(r##"class="gl" href="#g-uk-fragment""##));
    // the page rules (`link-unresolved`, `id-duplicate`) pass on the committed fixture
    assert_passes("composite");
    let mut headings = 0;
    for piece in page.split("<h").skip(1) {
        if !piece.starts_with(|c: char| ('1'..='6').contains(&c)) {
            continue;
        }
        headings += 1;
        let heading = piece.split("</h").next().unwrap_or_default();
        assert!(!heading.contains("class=\"gl\""), "a link inside a heading: {heading}");
    }
    assert!(headings > 3, "the page has headings to check");
}
