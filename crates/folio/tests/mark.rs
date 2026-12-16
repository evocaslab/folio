//! The page's version mark (`folio.page/1`): `build` writes it, `check` reads it back, and `--reproducible` or
//! `SOURCE_DATE_EPOCH` leaves the build time out.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use folio_core::Mark;

/// A fresh copy of `fixtures/minimal`.
fn page_dir(name: &str) -> PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/minimal");
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mark-{name}"));
    let _ = fs::remove_dir_all(&dst);
    fs::create_dir_all(&dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), dst.join(entry.file_name())).unwrap();
    }
    dst
}

/// Runs `folio <args> <dir>` without `SOURCE_DATE_EPOCH` unless `epoch`, and returns the exit status and stdout.
fn folio(args: &[&str], dir: &Path, epoch: bool) -> (bool, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_folio"));
    cmd.args(args).arg(dir).env_remove("SOURCE_DATE_EPOCH");
    if epoch {
        cmd.env("SOURCE_DATE_EPOCH", "0");
    }
    let out = cmd.output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

fn read(dir: &Path) -> (String, Mark) {
    let html = fs::read_to_string(dir.join("overview.html")).unwrap();
    let mark = Mark::from_page(&html).unwrap();
    (html, mark)
}

#[test]
fn a_build_records_the_time_and_check_reads_the_mark_back() {
    let dir = page_dir("timed");
    assert!(folio(&["build"], &dir, false).0);
    let (html, mark) = read(&dir);
    assert_eq!(mark.schema, "folio.page/1");
    assert_eq!(mark.folio, env!("CARGO_PKG_VERSION"));
    assert_eq!(mark.ui, folio_render::ui_tag());
    assert_eq!(mark.spec_sha256.len(), 64);
    let built = mark.built.unwrap();
    assert!(built.ends_with('Z') && built.len() == 20, "{built}");
    assert!(html.contains(&format!(r#"<meta name="generator" content="folio {}">"#, mark.folio)));

    // the recorded time does not make the page stale
    assert!(folio(&["build", "--check"], &dir, false).0);
    let (ok, stdout) = folio(&["check"], &dir, false);
    assert!(ok, "{stdout}");
    let line = stdout.lines().nth(1).unwrap();
    assert!(
        line.starts_with(&format!("built by folio {}, ui {}", mark.folio, mark.ui)),
        "{line}"
    );
    assert!(line.ends_with(&built), "{line}");
}

#[test]
fn reproducible_builds_give_the_same_bytes_without_a_time() {
    let dir = page_dir("reproducible");
    assert!(folio(&["build", "--reproducible"], &dir, false).0);
    let (first, mark) = read(&dir);
    assert_eq!(mark.built, None);
    assert!(folio(&["build", "--reproducible"], &dir, false).0);
    assert_eq!(read(&dir).0, first);
    assert!(folio(&["build"], &dir, true).0);
    assert_eq!(read(&dir).0, first, "SOURCE_DATE_EPOCH drops the time too");
}

#[test]
fn a_page_of_another_version_is_stale_and_check_says_why() {
    let dir = page_dir("stale");
    assert!(folio(&["build", "--reproducible"], &dir, false).0);
    let (html, mark) = read(&dir);
    let other = html.replace(&format!(r#""folio":"{}""#, mark.folio), r#""folio":"0.0.0""#);
    assert_ne!(other, html);
    fs::write(dir.join("overview.html"), other).unwrap();
    let (ok, stdout) = folio(&["check"], &dir, false);
    assert!(!ok);
    assert!(
        stdout.contains("output-stale") && stdout.contains("folio 0.0.0"),
        "{stdout}"
    );
}
