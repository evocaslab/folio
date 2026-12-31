//! Exit codes of the checking commands: 0 clean, 1 a finding, 2 an input could not be read, so nothing was judged.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// A copy of the files of the minimal fixture in an own folder.
fn page(name: &str) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("not-run-{name}"));
    let _ = fs::remove_dir_all(&dst);
    fs::create_dir_all(&dst).unwrap();
    for file in ["overview.yaml", "OVERVIEW.md", "overview.html"] {
        fs::copy(fixtures().join("minimal").join(file), dst.join(file)).unwrap();
    }
    dst
}

/// Puts a folder where `file` was: it exists and cannot be read, for any user.
fn make_unreadable(dir: &Path, file: &str) {
    fs::remove_file(dir.join(file)).unwrap();
    fs::create_dir(dir.join(file)).unwrap();
}

fn folio(args: &[&str], paths: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(args)
        .args(paths)
        .output()
        .unwrap()
}

fn code(args: &[&str], paths: &[&Path]) -> Option<i32> {
    folio(args, paths).status.code()
}

#[test]
fn check_of_a_clean_page_is_0_and_a_finding_is_1() {
    let dir = page("clean");
    assert_eq!(code(&["check"], &[&dir]), Some(0));
    assert_eq!(code(&["build", "--check"], &[&dir]), Some(0));
    fs::remove_file(dir.join("overview.html")).unwrap();
    assert_eq!(code(&["check"], &[&dir]), Some(1), "an unbuilt page is a finding");
    assert_eq!(code(&["build", "--check"], &[&dir]), Some(1));
    fs::remove_file(dir.join("OVERVIEW.md")).unwrap();
    assert_eq!(
        code(&["check"], &[&dir]),
        Some(1),
        "a source the spec names and lacks is a finding"
    );
    assert_eq!(code(&["build", "--check"], &[&dir]), Some(1));
}

#[test]
fn a_missing_page_folder_or_spec_is_2() {
    let empty = page("no-spec");
    fs::remove_file(empty.join("overview.yaml")).unwrap();
    let file = page("a-file").join("overview.yaml");
    for dir in [Path::new("/nonexistent"), &empty, &file] {
        assert_eq!(code(&["check"], &[dir]), Some(2), "{}", dir.display());
        assert_eq!(code(&["build", "--check"], &[dir]), Some(2), "{}", dir.display());
    }
}

#[test]
fn the_json_stream_keeps_the_load_line() {
    let out = folio(&["check", "--format", "json"], &[Path::new("/nonexistent")]);
    assert_eq!(out.status.code(), Some(2));
    let line: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(line["code"], "load");
}

#[test]
fn text_output_says_it_could_not_check() {
    let out = folio(&["check"], &[Path::new("/nonexistent")]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("could not check"), "{stderr}");
}

#[test]
fn an_unreadable_source_or_built_page_is_2() {
    for file in ["overview.yaml", "OVERVIEW.md", "overview.html"] {
        let dir = page(&format!("unreadable-{file}"));
        make_unreadable(&dir, file);
        assert_eq!(code(&["check"], &[&dir]), Some(2), "{file}");
        assert_eq!(code(&["build", "--check"], &[&dir]), Some(2), "{file}");
    }
}

#[test]
fn a_missing_site_folder_is_2_for_check() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("not-run-no-site");
    let _ = fs::remove_dir_all(&out);
    let site = fixtures().join("site");
    assert_eq!(code(&["check"], &[&site, Path::new("--site"), &out]), Some(2));
    // an unbuilt site is stale for `build --check`, an unreadable one is not judged
    assert_eq!(
        code(&["build", "--check"], &[&site, Path::new("--site"), &out]),
        Some(1)
    );
    fs::create_dir_all(out.join("index.html")).unwrap();
    assert_eq!(
        code(&["build", "--check"], &[&site, Path::new("--site"), &out]),
        Some(2)
    );
}

#[test]
fn a_reader_check_without_its_page_or_baseline_is_2() {
    let dir = page("reader");
    let missing = dir.join("missing");
    let baseline = dir.join("baseline.json");
    assert_eq!(code(&["check"], &[&dir, Path::new("--reader"), &baseline]), Some(2));
    assert_eq!(code(&["reader"], &[&dir, Path::new("--write"), &baseline]), Some(0));
    assert_eq!(code(&["check"], &[&dir, Path::new("--reader"), &baseline]), Some(0));
    assert_eq!(code(&["check"], &[&missing, Path::new("--reader"), &baseline]), Some(2));
}
