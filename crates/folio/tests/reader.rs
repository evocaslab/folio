//! `folio reader` and `folio check --reader`: a style-only change passes the baseline, a text change fails it.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PAGE: &str = r##"<!doctype html><html lang="en"><head><style>p { color: red }</style></head>
<body><h1>Plan</h1><div lang="en"><p>We ship <a href="#a">now</a>.</p></div>
<div lang="uk"><p>Випускаємо зараз.</p></div></body></html>"##;

fn dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("reader-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn folio(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio")).args(args).output().unwrap()
}

fn baseline_of(page: &Path, dir: &Path) -> PathBuf {
    let out = folio(&["reader", "--baseline", page.to_str().unwrap()]);
    assert!(out.status.success());
    let path = dir.join("reader.baseline");
    fs::write(&path, out.stdout).unwrap();
    path
}

#[test]
fn reader_prints_languages_in_reading_order() {
    let d = dir("view");
    let page = d.join("p.html");
    fs::write(&page, PAGE).unwrap();
    let out = folio(&["reader", page.to_str().unwrap()]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "@en\n# Plan\nWe ship now <#a>.\n@uk\nВипускаємо зараз.\n"
    );
}

#[test]
fn style_only_change_passes() {
    let d = dir("style");
    let page = d.join("p.html");
    fs::write(&page, PAGE).unwrap();
    let base = baseline_of(&page, &d);
    let restyled = PAGE
        .replace("color: red", "color: blue; margin: 0")
        .replace("<p>", "<p class=\"x\">")
        .replace("<h1>", "<h1 id=\"t\">");
    fs::write(&page, restyled).unwrap();
    let out = folio(&["check", page.to_str().unwrap(), "--reader", base.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn text_change_fails_with_a_diff() {
    let d = dir("text");
    let page = d.join("p.html");
    fs::write(&page, PAGE).unwrap();
    let base = baseline_of(&page, &d);
    fs::write(&page, PAGE.replace("We ship", "We never ship")).unwrap();
    let out = folio(&["check", page.to_str().unwrap(), "--reader", base.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("--- baseline") && text.contains("-sha256 ") && text.contains("+sha256 "),
        "{text}"
    );
}
