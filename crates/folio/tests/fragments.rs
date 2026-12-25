//! Slice 4 acceptance tests on the composite fixture: a stale fragment source fails `folio build` naming the fragment,
//! a fragment with a script or an unprefixed id fails, and the page holds each font file once.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/composite")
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
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("composite-{name}"));
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&fixture(), &dst);
    let path = dst.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} no longer contains {from:?}");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
    dst
}

fn build(dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["build", "--check"])
        .arg(dir)
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn page() -> String {
    let input = folio_load::load(&fixture()).unwrap();
    folio_core::validate(&input).unwrap();
    folio_render::render(&input).unwrap()
}

#[test]
fn committed_composite_page_is_current() {
    let out = build(&fixture());
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn stale_source_hash_fails_naming_the_fragment() {
    let dir = variant("stale", "brand.yaml", "#1f6f43", "#1f6f44");
    let out = build(&dir);
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(err.contains("stale fragment brand"), "{err}");
    assert!(err.contains("brand.yaml"), "{err}");
}

#[test]
fn changed_font_file_fails() {
    let dir = variant("font", "fonts/inter-700.woff2", "font 2", "font 3");
    let err = stderr(&build(&dir));
    assert!(err.contains("fragment brand: font fonts/inter-700.woff2"), "{err}");
}

#[test]
fn script_in_a_fragment_fails() {
    let dir = variant(
        "script",
        "brand.fragment.html",
        "<p class=",
        "<script>alert(1)</script><p class=",
    );
    let out = build(&dir);
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(err.contains("fragment brand"), "{err}");
    assert!(err.contains("<script> element is not allowed"), "{err}");
}

#[test]
fn unprefixed_id_fails() {
    let dir = variant(
        "unprefixed",
        "logo.fragment.html",
        r#"<p class="bk-specimen">"#,
        r#"<p id="specimen">"#,
    );
    let out = build(&dir);
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(err.contains("fragment logo"), "{err}");
    assert!(
        err.contains(r#"id "specimen" does not start with the prefix "logo-""#),
        "{err}"
    );
}

#[test]
fn unknown_section_in_include_fails() {
    let dir = variant(
        "section",
        "overview.yaml",
        "sections: [logo-lockup]",
        "sections: [logo-nope]",
    );
    let err = stderr(&build(&dir));
    assert!(err.contains("section logo-nope is not in the manifest"), "{err}");
}

#[test]
fn two_subsets_of_one_weight_each_carry_their_unicode_range() {
    let dir = variant(
        "font-subsets",
        "brand.fragment.json",
        r#""weight": 400,"#,
        r#""weight": 400, "unicode_range": "U+0000-00FF","#,
    );
    let path = dir.join("brand.fragment.json");
    let text = fs::read_to_string(&path).unwrap();
    let text = text.replace(r#""weight": 700,"#, r#""weight": 400, "unicode_range": "U+0400-045F","#);
    fs::write(&path, text).unwrap();

    let input = folio_load::load(&dir).unwrap();
    folio_core::validate(&input).unwrap();
    let html = folio_render::render(&input).unwrap();
    let faces: Vec<&str> = html.split("@font-face").skip(1).collect();
    assert_eq!(faces.len(), 2);
    for range in ["U+0000-00FF", "U+0400-045F"] {
        let with: Vec<_> = faces
            .iter()
            .filter(|f| f.contains(&format!("unicode-range:{range};")))
            .collect();
        assert_eq!(with.len(), 1, "{range}");
        assert!(with[0].contains("font-weight:400;"), "{range}");
    }
}

#[test]
fn each_font_file_is_inlined_once() {
    let html = page();
    let faces: Vec<&str> = html.split("@font-face").skip(1).collect();
    // Two distinct files (Inter 400 and 700); both fragments list Inter 400.
    assert_eq!(faces.len(), 2, "one @font-face per font hash");
    for face in &faces {
        let data = face.split("base64,").nth(1).and_then(|s| s.split(')').next()).unwrap();
        assert_eq!(html.matches(data).count(), 1, "font data appears more than once");
    }
    assert_eq!(html.matches("--bk-accent:#1f6f43").count(), 1, "shared tokens CSS once");
}

#[test]
fn one_table_of_contents_and_no_iframe() {
    let html = page();
    assert_eq!(html.matches("<nav class=\"toc\"").count(), 1);
    assert!(!html.contains("<iframe"));
    for id in ["brand-colours", "brand-type", "logo-lockup"] {
        assert!(html.contains(&format!(r##"<a href="#{id}">"##)), "toc lacks {id}");
        assert_eq!(html.matches(&format!(r#"id="{id}""#)).count(), 1, "{id} once");
    }
}

#[test]
fn renders_the_same_bytes_twice() {
    assert_eq!(page(), page());
}

#[cfg(unix)]
#[test]
fn a_fragment_html_symlink_is_refused_even_when_the_bytes_match() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("composite-html-link");
    let _ = fs::remove_dir_all(&dir);
    copy_dir(&fixture(), &dir);
    let path = dir.join("brand.fragment.html");
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(fixture().join("brand.fragment.html"), path).unwrap();
    assert!(matches!(
        folio_load::load_fragment(&dir, "brand"),
        Err(folio_load::LoadError::PathEscapes(_))
    ));
}
