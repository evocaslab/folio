//! `folio reader` and `folio check --reader`: a text change fails with a diff, a style-only or markup-only change
//! passes. The pages in `tests/reader/` are invented samples.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn page(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reader").join(name)
}

fn folio(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio")).args(args).output().unwrap()
}

/// A baseline of `base.html` in a fresh folder.
fn baseline(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("reader-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("reader.json");
    let out = folio(&[Path::new("reader"), &page("base.html"), Path::new("--write"), &file]);
    assert!(out.status.success());
    file
}

#[test]
fn reader_prints_the_reading_lines_per_language() {
    let out = folio(&[Path::new("reader"), &page("base.html")]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "[-]\n# Garden notes\n\
         [en]\n## Watering\n\
         Water the beds in the morning <https://example.org/morning>, not at noon.\n\
         Use a can.\nSkip rainy days.\n\
         [uk]\n## Полив\nПоливайте грядки зранку.\n"
    );
}

#[test]
fn golden_style_only_change_passes() {
    let base = baseline("style");
    let out = folio(&[Path::new("check"), &page("restyled.html"), Path::new("--reader"), &base]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn golden_text_change_fails_with_a_diff() {
    let base = baseline("text");
    let out = folio(&[Path::new("check"), &page("edited.html"), Path::new("--reader"), &base]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let diff: Vec<&str> = stdout.lines().filter(|l| !l.contains("sha256")).collect();
    assert_eq!(
        diff,
        [
            "  - Water the beds in the morning <https://example.org/morning>, not at noon.",
            "  + Water the beds in the evening <https://example.org/morning>, not at noon.",
        ]
    );
    assert!(stdout.starts_with("reader [en]: changed"), "{stdout}");
}

#[test]
fn reader_limits_html_baseline_and_saved_lines() {
    let base = baseline("large");
    let html = page("base.html");
    let lines = base.with_extension("json.txt");
    for file in [&lines, &base] {
        fs::File::create(file)
            .unwrap()
            .set_len(folio_load::MAX_FILE_BYTES + 1)
            .unwrap();
        let out = folio(&[Path::new("check"), &html, Path::new("--reader"), &base]);
        assert!(String::from_utf8_lossy(&out.stderr).contains("larger than"));
    }
    let out = folio(&[Path::new("reader"), &lines]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("larger than"));
}
