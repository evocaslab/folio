//! The gate's `scripts/diagrams-current.sh`: a committed diagram that differs from a fresh render fails it. A fake
//! renderer stands in for Atlas.

#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fixture folder with a model and one committed, current diagram.
fn fixture(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("diagrams-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("atlas")).unwrap();
    fs::create_dir_all(dir.join("diagrams")).unwrap();
    fs::write(dir.join("atlas/model"), "first").unwrap();
    fs::write(dir.join("diagrams/pickup.svg"), "<svg>pickup first</svg>\n").unwrap();
    dir
}

/// Runs the script on `dir`; returns its exit code and error output.
fn run(dir: &Path, version: &str) -> (Option<i32>, String) {
    let out = Command::new("bash")
        .arg(repo().join("scripts/diagrams-current.sh"))
        .arg(dir)
        .env(
            "ATLAS",
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/diagrams_current/fake-atlas.sh"),
        )
        .env("FAKE_ATLAS_VERSION", version)
        .output()
        .unwrap();
    (out.status.code(), String::from_utf8(out.stderr).unwrap())
}

#[test]
fn a_current_diagram_passes() {
    let (code, err) = run(&fixture("current"), "0.2.0");
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn a_stale_diagram_fails_and_names_the_file_and_the_command() {
    let dir = fixture("stale");
    fs::write(dir.join("atlas/model"), "second").unwrap();
    let (code, err) = run(&dir, "0.2.0");
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("diagrams/pickup.svg differs"), "{err}");
    assert!(err.contains("evocaslab-atlas render pickup "), "{err}");
}

#[test]
fn another_atlas_release_or_no_diagram_is_not_a_pass() {
    let dir = fixture("unchecked");
    let (code, err) = run(&dir, "0.1.0");
    assert_eq!(code, Some(2), "{err}");
    fs::remove_file(dir.join("diagrams/pickup.svg")).unwrap();
    let (code, err) = run(&dir, "0.2.0");
    assert_eq!(code, Some(2), "{err}");
}
