//! The `diagram` block (fixtures/diagrams): the committed page is current, holds Atlas's script once with its hash in
//! the policy, and an SVG with foreign content fails the build or loses it.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/diagrams")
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

/// A copy of the fixture with `add` put at the end of the flow's SVG.
fn variant(name: &str, add: &str) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("diagram-{name}"));
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&fixture(), &dst);
    let path = dst.join("diagrams/pickup.svg");
    let text = fs::read_to_string(&path).unwrap();
    let (head, tail) = text.rsplit_once("</svg>").unwrap();
    fs::write(&path, format!("{head}{add}</svg>{tail}")).unwrap();
    dst
}

fn folio(command: &str, dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .args([command])
        .arg(dir)
        .output()
        .unwrap()
}

#[test]
fn committed_page_is_current_and_passes_check() {
    let out = folio("check", &fixture());
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn one_copy_of_the_script_and_its_hash_in_the_policy() {
    let html = fs::read_to_string(fixture().join("overview.html")).unwrap();
    assert_eq!(html.matches("<svg data-atlas=").count(), 2);
    let script = folio_core::ATLAS_PAGE_SCRIPT.as_str();
    assert_eq!(html.matches(&format!("<script>{script}</script>")).count(), 1);
    // no copy from a picture: the per-SVG form of the script is nowhere (the kit's first-paint script reads its own tag)
    let kit = include_str!("../../folio-render/assets/ui/theme-init.js");
    assert_eq!(
        html.matches("document.currentScript").count(),
        kit.matches("document.currentScript").count()
    );
    let (_, policy) = html.split_once("Content-Security-Policy\" content=\"").unwrap();
    let (policy, _) = policy.split_once('"').unwrap();
    let hash = format!("'sha256-{}'", STANDARD.encode(Sha256::digest(script.as_bytes())));
    let scripts = policy.split(';').find(|p| p.trim().starts_with("script-src")).unwrap();
    assert!(scripts.contains(&hash), "{scripts}");
    assert!(!scripts.contains("unsafe"), "{scripts}");
}

#[test]
fn a_foreign_script_fails_the_build_and_handlers_and_references_never_reach_the_page() {
    let hostile = r#"<rect onload="alert(1)" href="https://evil.example/x" width="1" height="1"/>"#;
    let dir = variant("script", &format!("{hostile}<script>alert(2)</script>"));
    let before = fs::read(dir.join("overview.html")).unwrap();
    let out = folio("build", &dir);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("script that is not Atlas's"), "{said}");
    assert_eq!(fs::read(dir.join("overview.html")).unwrap(), before);

    let dir = variant("handlers", hostile);
    let out = folio("build", &dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let html = fs::read_to_string(dir.join("overview.html")).unwrap();
    for gone in ["onload", "alert(1)", "evil.example"] {
        assert!(!html.contains(gone), "{gone} reached the page");
    }
}

#[test]
fn a_box_with_its_inside_view_on_the_page_is_a_link_to_it() {
    let html = fs::read_to_string(fixture().join("overview.html")).unwrap();
    assert!(html.contains(r##"<a href="#diagram-pickup" id="containers/api""##));
    assert!(html.contains(r#"id="diagram-pickup""#));
}

#[test]
fn a_link_to_a_box_no_figure_has_fails_check() {
    let dir = variant("unknown-box", "");
    let source = dir.join("OVERVIEW.md");
    let text = fs::read_to_string(&source).unwrap();
    fs::write(&source, text.replace("#containers/api", "#containers/nope")).unwrap();
    assert!(folio("build", &dir).status.success());
    let out = folio("check", &dir);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains("link-unresolved") && said.contains("containers/nope"),
        "{said}"
    );
}
