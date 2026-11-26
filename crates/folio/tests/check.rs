//! Slice 5 acceptance tests: `folio check` on the committed fixtures finds nothing, and each rule has a fixture
//! variant that fails it and one that passes; `--format json` prints one `{code, path, message}` object per line.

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

/// The findings as JSON objects; asserts every line is one `{code, path, message}` object and the exit code fits.
fn findings(dir: &Path) -> Vec<Value> {
    let out = run(dir, true);
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    for f in &lines {
        let keys: Vec<&str> = f.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["code", "message", "path"], "{f}");
        assert!(f.as_object().unwrap().values().all(Value::is_string), "{f}");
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
    for name in ["mentalang", "composite"] {
        let dir = fixtures().join(name);
        assert_eq!(findings(&dir), Vec::<Value>::new(), "{name}");
        let text = run(&dir, false);
        assert!(text.status.success());
        assert!(String::from_utf8_lossy(&text.stdout).starts_with("ok: "));
    }
}

#[test]
fn load_fails_on_a_broken_spec() {
    let dir = variant("load", "overview.yaml", "schema: 1", "schema: [1");
    assert_eq!(codes(&dir), ["load"]);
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
fn size_budget_fails_over_the_budget_and_passes_within_it() {
    let bad = variant(
        "size-bad",
        "overview.yaml",
        "schema: 1\n",
        "schema: 1\ncheck: {max_bytes: 1000}\n",
    );
    assert_eq!(codes(&bad), ["size-budget"]);
    let good = variant(
        "size-good",
        "overview.yaml",
        "schema: 1\n",
        "schema: 1\ncheck: {max_bytes: 100000}\n",
    );
    assert_eq!(codes(&good), Vec::<String>::new());
}

#[test]
fn deny_pattern_fails_on_a_match_and_passes_without_one() {
    let deny =
        |pattern: &str| format!("schema: 1\ncheck:\n  deny_patterns:\n    - {{pattern: '{pattern}', why: test}}\n");
    let bad = variant("deny-bad", "overview.yaml", "schema: 1\n", &deny("фікстур(?!и)"));
    let found = findings(&bad);
    let paths: Vec<&str> = found.iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert!(found.iter().all(|f| f["code"] == "deny-pattern"), "{found:?}");
    assert_eq!(paths, ["title.uk"]);
    let in_md = variant("deny-md", "overview.yaml", "schema: 1\n", &deny("include. block"));
    let found = findings(&in_md);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path"], "OVERVIEW.md:7");
    let good = variant(
        "deny-good",
        "overview.yaml",
        "schema: 1\n",
        &deny("nowhere-in-the-text"),
    );
    assert_eq!(codes(&good), Vec::<String>::new());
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
