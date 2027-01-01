//! `folio init` writes a page folder that passes `folio check`; the spec reference (`docs/spec.md`) is current and
//! every block example in it builds.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn folio(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio")).args(args).output().unwrap()
}

/// A fresh, missing folder under the test tmp dir.
fn fresh(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("init-{name}"));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn init_writes_a_folder_that_passes_check() {
    for langs in ["en", "en,uk", "uk,ru,en"] {
        let dir = fresh(&langs.replace(',', "-"));
        let out = folio(&["init", dir.to_str().unwrap(), "--lang", langs, "--name", "Demo"]);
        let stdout = text(&out.stdout);
        assert!(out.status.success(), "init {langs}: {stdout}{}", text(&out.stderr));
        assert!(
            stdout.contains("is current"),
            "init prints the build --check line: {stdout}"
        );
        assert!(
            stdout.contains("passes every check"),
            "init prints the check line: {stdout}"
        );
        let check = folio(&["check", dir.to_str().unwrap()]);
        assert!(check.status.success(), "check {langs}: {}", text(&check.stdout));
        let built = folio(&["build", "--check", dir.to_str().unwrap()]);
        assert!(built.status.success(), "build --check {langs}: {}", text(&built.stderr));
    }
}

#[test]
fn init_names_the_page_after_the_folder_and_writes_one_source_per_language() {
    let dir = fresh("my-page");
    let out = folio(&["init", dir.to_str().unwrap(), "--lang", "en,uk"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let spec = fs::read_to_string(dir.join("overview.yaml")).unwrap();
    assert!(spec.contains("name: \"init-my-page\""), "{spec}");
    for file in ["OVERVIEW.md", "OVERVIEW.uk.md", "overview.html"] {
        assert!(dir.join(file).is_file(), "{file} is missing");
    }
}

#[test]
fn init_refuses_a_folder_that_is_not_empty_and_touches_nothing() {
    let dir = fresh("busy");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("notes.txt"), "mine").unwrap();
    let out = folio(&["init", dir.to_str().unwrap()]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("not empty"), "{}", text(&out.stderr));
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(dir.join("notes.txt")).unwrap(), "mine");
}

#[test]
fn init_refuses_an_unknown_language() {
    let dir = fresh("lang");
    let out = folio(&["init", dir.to_str().unwrap(), "--lang", "xx"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("xx"), "{}", text(&out.stderr));
    assert!(!dir.exists());
}

#[test]
fn the_committed_reference_equals_folio_schema_markdown() {
    let out = folio(&["schema", "--markdown"]);
    assert!(out.status.success());
    let committed = fs::read_to_string(root().join("docs/spec.md")).unwrap();
    assert_eq!(
        committed,
        text(&out.stdout),
        "docs/spec.md is stale: run `folio schema --markdown > docs/spec.md`"
    );
}

#[test]
fn every_block_example_of_the_reference_builds() {
    assert!(!folio_core::EXAMPLES.is_empty());
    for example in folio_core::EXAMPLES {
        let dir = fresh(&format!("example-{}", example.kind));
        for (name, content) in folio_core::example_page(example) {
            let path = dir.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        let out = folio(&["build", "--reproducible", dir.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "example `{}` does not build:\n{}{}",
            example.kind,
            text(&out.stdout),
            text(&out.stderr)
        );
    }
}

#[test]
fn the_skill_agent_help_and_readme_point_to_init_and_the_reference() {
    let help = text(&folio(&["agent-help"]).stdout);
    assert!(help.contains("folio init"), "agent-help names init");
    assert!(help.contains("schema --markdown"), "agent-help names the reference");
    let skill = fs::read_to_string(root().join("skills/folio/SKILL.md")).unwrap();
    assert!(
        skill.contains("folio init") && skill.contains("docs/spec.md"),
        "the skill points to both"
    );
    let readme = fs::read_to_string(root().join("README.md")).unwrap();
    let use_section = readme.split("\n## Use 🚀\n").nth(1).unwrap();
    let first_command = use_section
        .lines()
        .find(|l| l.contains("folio") || l.contains("cargo run"))
        .unwrap();
    assert!(
        first_command.contains("init"),
        "README Use starts with init: {first_command}"
    );
}
