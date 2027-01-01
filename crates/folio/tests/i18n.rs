//! Translation units (schema 2): the Zorblat fixture is English-only plus units and builds the same page; an edit
//! of one English paragraph makes exactly its units stale; `todo` and `set` round-trip; `update` follows moved blocks;
//! a `draft` language only warns; the features block translates through units and fails on a bad file.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/zorblat")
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

/// A fresh copy of the Zorblat fixture with `from` replaced by `to` in `file`.
fn variant(name: &str, file: &str, from: &str, to: &str) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("i18n-{name}"));
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&fixture(), &dst);
    let path = dst.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} no longer contains {from:?}");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
    dst
}

fn folio(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio")).args(args).output().unwrap()
}

/// `folio check --format json` lines of the i18n rules, as `(code, path, warning)`.
fn i18n_findings(dir: &Path) -> Vec<(String, String, bool)> {
    let out = folio(&["check", "--format", "json", dir.to_str().unwrap()]);
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|f| f["code"].as_str().unwrap().starts_with("i18n-"))
        .map(|f| {
            (
                f["code"].as_str().unwrap().to_owned(),
                f["path"].as_str().unwrap().to_owned(),
                f["warning"].as_bool().unwrap_or(false),
            )
        })
        .collect()
}

const PARA: &str = "A plant-care journal.";

#[test]
fn english_only_spec_with_units_builds_the_committed_page() {
    let spec = fs::read_to_string(fixture().join("overview.yaml")).unwrap();
    assert!(
        spec.contains("schema: 2") && spec.contains("sources: OVERVIEW.md"),
        "{spec}"
    );
    assert!(!fixture().join("OVERVIEW.uk.md").exists());
    let mut input = folio_load::load(&fixture()).unwrap();
    for lang in ["uk", "en", "ru"] {
        assert!(input.spec.title.contains_key(lang), "title misses {lang}");
        assert!(input.sources.contains_key(lang), "no {lang} source");
    }
    let committed = fs::read_to_string(fixture().join("overview.html")).unwrap();
    // as `folio check` does: the last commit depends on the checkout (a shallow CI clone may have none)
    input
        .mark
        .carry_provenance(&folio_core::Mark::from_page(&committed).unwrap());
    let html = folio_render::render(&input).unwrap();
    assert!(
        html == committed,
        "the schema-2 fixture no longer builds the committed page"
    );
    assert!(
        html.contains("Вебзастосунок для догляду за рослинами."),
        "the uk paragraph is missing"
    );
}

#[test]
fn an_edited_english_paragraph_makes_exactly_its_units_stale() {
    let dir = variant("edit", "OVERVIEW.md", PARA, "A plant-care journal for phones.");
    let found = i18n_findings(&dir);
    assert_eq!(
        found,
        [
            ("i18n-stale".to_owned(), "i18n/uk/OVERVIEW.yaml:s1.b1".to_owned(), false),
            ("i18n-stale".to_owned(), "i18n/ru/OVERVIEW.yaml:s1.b1".to_owned(), false),
        ]
    );
    let out = folio(&["check", dir.to_str().unwrap()]);
    assert!(
        !out.status.success(),
        "a stale unit of a required language fails the check"
    );
}

#[test]
fn todo_and_set_round_trip() {
    let dir = variant("todo-set", "OVERVIEW.md", PARA, "A plant-care journal for phones.");
    let d = dir.to_str().unwrap();
    let out = folio(&["i18n", "todo", d, "--lang", "uk", "--json"]);
    assert!(out.status.success());
    let mut todo: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(todo.len(), 1, "{todo:?}");
    assert_eq!(todo[0]["doc"], "OVERVIEW");
    assert_eq!(todo[0]["id"], "s1.b1");
    assert!(todo[0]["old"].as_str().unwrap().starts_with("Вебзастосунок"));
    todo[0]["text"] = Value::from("Щоденник догляду за рослинами на телефоні.");
    let answers = dir.join("answers.json");
    fs::write(&answers, serde_json::to_string(&todo).unwrap()).unwrap();
    let out = folio(&["i18n", "set", d, "--lang", "uk", "--from", answers.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let again = folio(&["i18n", "todo", d, "--lang", "uk", "--json"]);
    assert_eq!(
        serde_json::from_slice::<Vec<Value>>(&again.stdout).unwrap(),
        Vec::<Value>::new()
    );
    assert_eq!(
        i18n_findings(&dir),
        [("i18n-stale".to_owned(), "i18n/ru/OVERVIEW.yaml:s1.b1".to_owned(), false)]
    );
    let html = folio_render::render(&folio_load::load(&dir).unwrap()).unwrap();
    assert!(html.contains("Щоденник догляду за рослинами на телефоні."));
}

#[test]
fn a_schema_2_glossary_is_english_only_and_its_texts_become_units() {
    let dir = variant(
        "glossary",
        "overview.yaml",
        "- id: questions\n",
        "- id: vocabulary\n  icon: info\n  label: Vocabulary\n  blocks:\n  - glossary:\n      from: docs/glossary.yaml\n- id: questions\n",
    );
    fs::write(
        dir.join("docs/glossary.yaml"),
        "terms:\n  - id: gate\n    term: Gate\n    def: Where a check stops a change.\n",
    )
    .unwrap();
    let out = folio(&["i18n", "todo", dir.to_str().unwrap(), "--lang", "uk", "--json"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let todo: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    let ids: Vec<&str> = todo.iter().filter_map(|t| t["id"].as_str()).collect();
    for key in ["glossary.gate.term", "glossary.gate.def"] {
        assert!(ids.contains(&key), "{key} is not a todo unit: {ids:?}");
    }
}

#[test]
fn update_keeps_units_with_their_paragraph_when_one_is_inserted() {
    let dir = variant(
        "update",
        "OVERVIEW.md",
        PARA,
        "A new first paragraph.\n\nA plant-care journal.",
    );
    let d = dir.to_str().unwrap();
    assert!(folio(&["i18n", "update", d]).status.success());
    let out = folio(&["i18n", "todo", d, "--lang", "ru", "--json"]);
    let todo: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    let ids: Vec<&str> = todo.iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["s1.b1"], "only the inserted paragraph is new");
    assert!(todo[0].get("old").is_none(), "{todo:?}");
}

#[test]
fn update_keeps_the_units_of_every_section_when_a_section_is_inserted() {
    let dir = variant("insert-section", "OVERVIEW.md", "## 2. The name", "## 2. The name");
    let md = dir.join("OVERVIEW.md");
    let mut text = fs::read_to_string(&md).unwrap();
    for n in (2..=9).rev() {
        text = text.replacen(&format!("\n## {n}. "), &format!("\n## {}. ", n + 1), 1);
    }
    text = text.replacen(
        "\n## 3. The name",
        "\n## 2. Roadmap\n\nWhat comes next.\n\n## 3. The name",
        1,
    );
    fs::write(&md, text).unwrap();
    let d = dir.to_str().unwrap();
    let out = folio(&["i18n", "update", d]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    for lang in ["uk", "ru"] {
        let out = folio(&["i18n", "todo", d, "--lang", lang, "--json"]);
        let todo: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
        let ids: Vec<&str> = todo.iter().map(|t| t["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["s2.h", "s2.b1"], "{lang}: only the new section is todo");
    }
    let units = fs::read_to_string(dir.join("i18n/uk/OVERVIEW.yaml")).unwrap();
    assert!(
        units.contains("text: \"## 3. Назва\""),
        "the moved heading is renumbered"
    );
}

#[test]
fn a_draft_language_only_warns_and_shows_english() {
    let dir = variant(
        "draft",
        "overview.yaml",
        "  name: Русский\n",
        "  name: Русский\n  status: draft\n",
    );
    let md = dir.join("OVERVIEW.md");
    let text = fs::read_to_string(&md).unwrap();
    fs::write(&md, text.replacen(PARA, "A plant-care journal for phones.", 1)).unwrap();
    let found = i18n_findings(&dir);
    assert!(found.contains(&("i18n-stale".to_owned(), "i18n/ru/OVERVIEW.yaml:s1.b1".to_owned(), true)));
    assert!(found.contains(&("i18n-stale".to_owned(), "i18n/uk/OVERVIEW.yaml:s1.b1".to_owned(), false)));
    // the page shows the English paragraph in both, marked as English under a note in the page language
    let html = folio_render::render(&folio_load::load(&dir).unwrap()).unwrap();
    for (lang, note) in [
        ("ru", "Ещё не переведено; показано на английском"),
        ("uk", "Ще не перекладено; показано англійською"),
    ] {
        let marked = format!(
            "<div class=\"fallback\" lang=\"en\"><p class=\"fallback-note\" lang=\"{lang}\">{note}</p>\n<p>A plant-care journal for phones."
        );
        assert!(html.contains(&marked), "no marked {lang} fallback");
    }
    assert!(!html.contains("folio-fallback"), "a fallback mark leaked into the page");
}

const SUMMARY: &str = "Ukrainian and Russian as equals, plus English.";

#[test]
fn the_features_block_shows_every_feature_in_every_language() {
    let html = folio_render::render(&folio_load::load(&fixture()).unwrap()).unwrap();
    for (lang, name, status) in [
        ("uk", "Інтерфейс трьома мовами", "Частково готово"),
        ("en", "Interface in three languages", "Partly built"),
        ("ru", "Интерфейс на трёх языках", "Частично готово"),
    ] {
        let card = format!("<b>{name}</b> <span class=\"chip st-partial\">{status}</span>");
        assert!(html.contains(&card), "no {lang} feature card {card:?}");
    }
    assert_eq!(
        html.matches(r#"<ul class="cards features">"#).count(),
        3,
        "one list per language"
    );
}

#[test]
fn a_changed_feature_summary_makes_its_units_stale() {
    let dir = variant(
        "feature-edit",
        "docs/features.json",
        SUMMARY,
        "Ukrainian, Russian and English.",
    );
    assert_eq!(
        i18n_findings(&dir),
        [
            (
                "i18n-stale".to_owned(),
                "i18n/uk/spec.yaml:features.f.interface-languages.summary".to_owned(),
                false
            ),
            (
                "i18n-stale".to_owned(),
                "i18n/ru/spec.yaml:features.f.interface-languages.summary".to_owned(),
                false
            ),
        ]
    );
}

#[test]
fn a_missing_features_file_or_another_schema_fails_the_check() {
    for (name, file, from, to, says) in [
        (
            "feature-file",
            "overview.yaml",
            "docs/features.json",
            "docs/nofeatures.json",
            "nofeatures.json",
        ),
        (
            "feature-schema",
            "docs/features.json",
            "\"schema\": 1",
            "\"schema\": 2",
            "features schema 2",
        ),
    ] {
        let dir = variant(name, file, from, to);
        let out = folio(&["check", "--format", "json", dir.to_str().unwrap()]);
        assert!(!out.status.success(), "{name}: the check passed");
        let stdout = String::from_utf8(out.stdout).unwrap();
        let load: Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
        assert_eq!(load["code"], "load", "{name}: {stdout}");
        assert!(load["message"].as_str().unwrap().contains(says), "{name}: {stdout}");
    }
}

#[test]
fn a_schema_2_spec_with_per_language_sources_is_refused() {
    let dir = variant(
        "per-language-sources",
        "overview.yaml",
        "sources: OVERVIEW.md",
        "sources: {en: OVERVIEW.md, uk: OVERVIEW.uk.md}",
    );
    let out = folio(&["check", "--format", "json", dir.to_str().unwrap()]);
    assert!(!out.status.success(), "the check passed");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let load: Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
    assert_eq!(load["code"], "load", "{stdout}");
    assert!(
        load["message"]
            .as_str()
            .unwrap()
            .contains("the one English Markdown file"),
        "{stdout}"
    );
}

#[test]
fn an_orphan_unit_is_reported_and_its_heading_shows_english() {
    let dir = variant("orphan", "i18n/uk/OVERVIEW.yaml", "- id: s1.h\n", "- id: s99.h\n");
    let found = i18n_findings(&dir);
    assert!(found.contains(&(
        "i18n-orphan".to_owned(),
        "i18n/uk/OVERVIEW.yaml:s99.h".to_owned(),
        false
    )));
    assert!(found.contains(&("i18n-stale".to_owned(), "i18n/uk/OVERVIEW.yaml:s1.h".to_owned(), false)));
    let html = folio_render::render(&folio_load::load(&dir).unwrap()).unwrap();
    assert!(
        html.contains(
            "<summary><h3 lang=\"en\">What the product is</h3></summary>\n<p class=\"fallback-note\" lang=\"uk\">Ще не перекладено; показано англійською</p>"
        ),
        "the English section heading is not marked"
    );
}

#[test]
fn import_does_not_take_the_english_of_a_features_file_as_a_translation() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("i18n-import-features");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let files = [
        (
            "overview.yaml",
            "name: P\nlanguages:\n  - {code: en, label: EN, name: English}\n  - {code: uk, label: UK, name: U}\n\
             title: {en: T, uk: Т}\nsources: {en: OVERVIEW.md, uk: OVERVIEW.uk.md}\ntabs:\n  - id: overview\n    \
             icon: info\n    label: {en: O, uk: О}\n    blocks:\n      - features: {from: features.json}\n",
        ),
        ("OVERVIEW.md", "# P\n\nIntro.\n"),
        ("OVERVIEW.uk.md", "# P\n\nВступ.\n"),
        (
            "features.json",
            r#"{"schema": 1, "features": [{"id": "f.one", "name": "One", "summary": "First.", "status": "built"}]}"#,
        ),
    ];
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
    let out = folio(&["i18n", "import", dir.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let units = fs::read_to_string(dir.join("i18n/uk/spec.yaml")).unwrap();
    assert!(units.contains("title"), "{units}");
    assert!(!units.contains("features.f.one"), "{units}");
}

#[test]
fn import_refuses_a_schema_2_page_and_keeps_its_units() {
    let dir = variant("import-twice", "overview.yaml", "schema: 2\n", "schema: 2\n");
    let units = dir.join("i18n/uk/spec.yaml");
    let before = fs::read_to_string(&units).unwrap();
    let out = folio(&["i18n", "import", dir.to_str().unwrap()]);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("is schema 2, not 1"), "{said}");
    assert_eq!(fs::read_to_string(&units).unwrap(), before);
}

#[test]
fn set_refuses_an_unknown_doc_and_keeps_the_units() {
    let dir = variant("unknown-doc", "OVERVIEW.md", PARA, "Edited.");
    let units = dir.join("i18n/uk/OVERVIEW.yaml");
    let before = fs::read_to_string(&units).unwrap();
    let answers = dir.join("answers.json");
    fs::write(&answers, r#"[{"doc":"nope","id":"title","text":"x"}]"#).unwrap();
    let out = folio(&[
        "i18n",
        "set",
        dir.to_str().unwrap(),
        "--lang",
        "uk",
        "--from",
        answers.to_str().unwrap(),
    ]);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains("is not a unit document of this page"), "{said}");
    assert_eq!(fs::read_to_string(&units).unwrap(), before);
}

#[test]
fn set_limits_the_answers_file() {
    let dir = variant("large-set", "OVERVIEW.md", PARA, "Edited.");
    let answers = dir.join("answers.json");
    fs::File::create(&answers)
        .unwrap()
        .set_len(folio_load::MAX_FILE_BYTES + 1)
        .unwrap();
    let out = folio(&[
        "i18n",
        "set",
        dir.to_str().unwrap(),
        "--lang",
        "uk",
        "--from",
        answers.to_str().unwrap(),
    ]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("larger than"));
}
