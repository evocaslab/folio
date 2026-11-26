//! Slice 2 acceptance tests: the committed JSON Schema is current, an unknown key fails the load with file and key,
//! and a text missing a language fails with the item id and the language.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

/// Copy the composite fixture (schema 1, a text map per language) to a fresh folder under the test tmp dir,
/// replacing `from` with `to` in `overview.yaml`.
fn variant(name: &str, from: &str, to: &str) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&root().join("fixtures/composite"), &dst);
    let spec = dst.join("overview.yaml");
    let text = fs::read_to_string(&spec).unwrap();
    assert!(text.contains(from), "fixture no longer contains {from:?}");
    fs::write(&spec, text.replacen(from, to, 1)).unwrap();
    dst
}

#[test]
fn committed_schema_equals_folio_schema() {
    let committed = fs::read_to_string(root().join("schema/overview.schema.json")).unwrap();
    assert_eq!(
        committed,
        folio_core::json_schema(),
        "stale: run `cargo run -q -- schema > schema/overview.schema.json`"
    );
}

#[test]
fn files_key_fails_with_file_and_key() {
    let dir = variant("unknown-key", "\nname: Composite", "\nfiles: [a.md]\nname: Composite");
    let err = folio_load::load(&dir).unwrap_err().to_string();
    assert!(err.contains("overview.yaml"), "{err}");
    assert!(err.contains("files"), "{err}");
}

#[test]
fn unknown_nested_key_names_the_key() {
    let dir = variant(
        "unknown-nested",
        "wordmark: {lead: Compo,",
        "wordmark: {extra: x, lead: Compo,",
    );
    let err = folio_load::load(&dir).unwrap_err().to_string();
    assert!(err.contains("overview.yaml") && err.contains("extra"), "{err}");
}

#[test]
fn text_missing_a_language_names_item_and_language() {
    let dir = variant("missing-lang", ", uk: \"Composite: фікстура\"}", "}");
    let input = folio_load::load(&dir).unwrap();
    let findings = folio_core::validate(&input).unwrap_err();
    assert!(
        findings.iter().any(|f| f.path == "title" && f.message.contains("uk")),
        "{findings:?}"
    );
}

#[test]
fn wrong_schema_number_fails() {
    let dir = variant("schema-number", "schema: 1", "schema: 9");
    let input = folio_load::load(&dir).unwrap();
    let findings = folio_core::validate(&input).unwrap_err();
    assert!(findings.iter().any(|f| f.path == "schema"), "{findings:?}");
}
