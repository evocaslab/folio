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

/// Runs git in `dir`, apart from the user's and a calling hook's settings, and returns its stdout.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn a_shallow_clone_records_the_commit_of_the_sources_or_none() {
    let origin = page_dir("shallow-origin");
    git(&origin, &["init", "--quiet", "--initial-branch=main"]);
    let commit = |message: &str| {
        git(&origin, &["add", "--all"]);
        git(&origin, &["commit", "--quiet", "--message", message]);
        git(&origin, &["rev-parse", "HEAD"])
    };
    // the sources are in a folder of their own, so that later commits leave them alone
    let page = origin.join("page");
    fs::create_dir(&page).unwrap();
    for entry in fs::read_dir(&origin).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            fs::rename(entry.path(), page.join(entry.file_name())).unwrap();
        }
    }
    fs::write(origin.join("other"), "0").unwrap();
    commit("start");
    let spec = page.join("overview.yaml");
    let text = fs::read_to_string(&spec).unwrap();
    fs::write(&spec, format!("{text}# changed\n")).unwrap();
    let sources = commit("sources");
    fs::write(origin.join("other"), "1").unwrap();
    commit("unrelated");

    let recorded = |depth: &str| {
        let clone = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mark-shallow-{depth}"));
        let _ = fs::remove_dir_all(&clone);
        let url = format!("file://{}", origin.canonicalize().unwrap().display());
        git(
            Path::new(env!("CARGO_TARGET_TMPDIR")),
            &["clone", "--quiet", "--depth", depth, &url, clone.to_str().unwrap()],
        );
        assert!(folio(&["build"], &clone.join("page"), false).0);
        read(&clone.join("page")).1.commit
    };
    assert_eq!(recorded("1"), None, "HEAD did not change the sources");
    assert_eq!(
        recorded("2"),
        None,
        "the cut is at the commit of the sources, which cannot be told"
    );
    assert_eq!(recorded("3"), Some(sources));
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
