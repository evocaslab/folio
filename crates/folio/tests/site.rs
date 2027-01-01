//! Site mode acceptance tests: the file set and its policy (criterion 1), icons (2), `folio check --site` (5), the
//! analytics beacon (7) and the same-bytes rule.

#![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

const FILES: [&str; 7] = [
    "index.html",
    "404.html",
    "site.css",
    "site.js",
    "favicon.svg",
    "llms.txt",
    "sitemap.xml",
];

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/site")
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

/// A scratch copy of the site fixture, with `from` replaced by `to` in the spec when given.
fn scratch(name: &str, edit: Option<(&str, &str)>) -> PathBuf {
    let dst = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("site-{name}"));
    let _ = fs::remove_dir_all(&dst);
    copy_dir(&fixture(), &dst);
    if let Some((from, to)) = edit {
        let path = dst.join("overview.yaml");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(from), "overview.yaml no longer contains {from:?}");
        fs::write(&path, text.replacen(from, to, 1)).unwrap();
    }
    dst
}

fn folio(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(args)
        .arg(dir)
        .output()
        .unwrap()
}

fn build(dir: &Path) -> PathBuf {
    let out = dir.join("out");
    let run = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("build")
        .arg(dir)
        .arg("--site")
        .arg(&out)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    out
}

fn site_codes(dir: &Path) -> Vec<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["check", "--format", "json"])
        .arg(dir)
        .arg("--site")
        .arg(dir.join("out"))
        .output()
        .unwrap();
    let codes: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["code"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(out.status.success(), codes.is_empty());
    codes
}

fn read(dir: &Path, file: &str) -> String {
    fs::read_to_string(dir.join("out").join(file)).unwrap()
}

#[test]
fn build_writes_nothing_when_the_rendered_site_breaks_a_rule() {
    let dir = scratch(
        "refused",
        Some(("name: Folio Site\n", "name: Folio Site\ncheck: {max_bytes: 1000}\n")),
    );
    let out = dir.join("out");
    let run = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("build")
        .arg(&dir)
        .arg("--site")
        .arg(&out)
        .output()
        .unwrap();
    assert!(!run.status.success());
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(
        said.contains("size-budget") && said.contains("nothing written"),
        "{said}"
    );
    assert!(!out.exists(), "the refused build left {}", out.display());
}

/// A fixture whose spec has no `site:` key, and an out folder that does not exist.
fn without_a_site_key(name: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/composite");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("site-{name}"));
    let _ = fs::remove_dir_all(&out);
    (dir, out)
}

#[test]
fn check_site_refuses_a_spec_without_a_site_key() {
    let (dir, out) = without_a_site_key("no-key-check");
    let run = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["check", "--format", "json"])
        .arg(&dir)
        .arg("--site")
        .arg(&out)
        .output()
        .unwrap();
    assert!(!run.status.success());
    // the renderer refuses such a spec too, with the same words, so the whole finding is compared
    let said = String::from_utf8_lossy(&run.stdout);
    let found: Value = serde_json::from_str(said.trim()).unwrap();
    assert_eq!(found["path"], "site", "{said}");
    assert_eq!(found["message"], "the spec has no site: key", "{said}");
}

#[test]
fn build_site_refuses_a_spec_without_a_site_key() {
    let (dir, out) = without_a_site_key("no-key-build");
    let run = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("build")
        .arg(&dir)
        .arg("--site")
        .arg(&out)
        .output()
        .unwrap();
    assert!(!run.status.success());
    let said = String::from_utf8_lossy(&run.stderr);
    let refusal = format!("the spec in {} has no site: key", dir.display());
    assert!(said.contains(&refusal), "{said}");
    assert!(!out.exists(), "the refused build left {}", out.display());
}

#[test]
fn site_writes_the_file_set_with_a_strict_csp() {
    let dir = scratch("files", None);
    let out = build(&dir);
    for f in FILES {
        assert!(out.join(f).is_file(), "{f} missing");
    }
    for f in ["index.html", "404.html"] {
        let html = read(&dir, f);
        assert!(!html.contains("<style"), "{f} has a <style>");
        assert!(!html.contains("style="), "{f} has a style attribute");
        assert!(
            !html.lines().any(|l| l.contains("<script") && !l.contains("src=")),
            "{f} has an inline script"
        );
    }
    let index = read(&dir, "index.html");
    assert!(index.contains("style-src 'self'"));
    assert!(index.contains("script-src 'self'"));
    assert!(index.contains(r#"<link rel="stylesheet" href="site.css">"#));
    assert!(index.contains(r#"src="site.js""#));
    assert!(!index.contains("cloudflareinsights"));
    assert!(read(&dir, "sitemap.xml").contains("https://example.github.io/folio-site/"));
    assert!(read(&dir, "llms.txt").starts_with("# Folio Site"));
}

#[test]
fn menu_headings_and_tabs_carry_named_icons() {
    let dir = scratch("icons", None);
    build(&dir);
    let index = read(&dir, "index.html");
    let nav = index.split("<nav class=\"site-nav\"").nth(1).unwrap();
    let nav = nav.split("</nav>").next().unwrap();
    assert_eq!(nav.matches("<svg").count(), 3, "one icon per menu entry");
    // the section headings and the tab buttons
    assert!(index.contains("<h3><svg"), "a heading icon");
    assert!(index.matches("<svg").count() >= 8, "menu, headings and tabs");
    // an unknown icon name is refused by `folio check`
    let bad = scratch("icons-bad", Some(("icon: terminal}", "icon: nope}")));
    let run = folio(&["check"], &bad);
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        !run.status.success() && out.contains(r#"contract site.menu[0]: icon "nope" is not built in"#),
        "{out}"
    );
}

#[test]
fn an_example_item_id_in_a_site_readme_without_items_is_not_a_reference() {
    let dir = scratch("example-ids", None);
    let readme = dir.join("README.md");
    let text = fs::read_to_string(&readme).unwrap();
    fs::write(&readme, format!("{text}\nAn id looks like D-1 or Q-2.\n")).unwrap();
    build(&dir);
    assert_eq!(site_codes(&dir), Vec::<String>::new());
}

#[test]
fn check_passes_on_the_output_and_fails_on_inline_style_or_script() {
    let dir = scratch("check", None);
    build(&dir);
    assert_eq!(site_codes(&dir), Vec::<String>::new());

    let index = dir.join("out/index.html");
    let good = fs::read_to_string(&index).unwrap();
    let cases = [
        ("<style>p { color: red }</style></head>", "site-inline-style"),
        ("<p style=\"color:red\">x</p></body>", "site-inline-style"),
        ("<script>alert(1)</script></body>", "site-inline-script"),
        ("<p onclick=\"x()\">x</p></body>", "site-inline-script"),
    ];
    for (tail, code) in cases {
        let (head, rest) = if tail.ends_with("</head>") {
            ("</head>", tail)
        } else {
            ("</body>", tail)
        };
        fs::write(&index, good.replacen(head, rest, 1)).unwrap();
        let found = site_codes(&dir);
        assert!(found.iter().any(|c| c == code), "{tail}: {found:?}");
    }
    // a stale file is reported too
    fs::write(&index, &good).unwrap();
    fs::write(dir.join("out/site.css"), "p{}").unwrap();
    assert!(site_codes(&dir).iter().any(|c| c == "output-stale"));
}

#[test]
fn check_fails_with_site_csp_when_policy_is_weakened_or_missing() {
    let dir = scratch("csp", None);
    build(&dir);
    let index = dir.join("out/index.html");
    let good = fs::read_to_string(&index).unwrap();

    let weakened = good.replacen("script-src 'self'", "script-src 'self' 'unsafe-inline'", 1);
    assert_ne!(weakened, good);
    fs::write(&index, weakened).unwrap();
    let found = site_codes(&dir);
    assert!(found.iter().any(|c| c == "site-csp"), "weakened CSP: {found:?}");

    let without = good
        .lines()
        .filter(|l| !l.contains("Content-Security-Policy"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_ne!(without, good);
    fs::write(&index, without).unwrap();
    let found = site_codes(&dir);
    assert!(found.iter().any(|c| c == "site-csp"), "missing CSP: {found:?}");
}

#[test]
fn the_beacon_adds_exactly_two_hosts_when_on() {
    let token = "00000000000000000000000000000000";
    let on = scratch(
        "beacon",
        Some((
            "  footer:\n",
            &format!("  analytics: {{cloudflare_token: \"{token}\"}}\n  footer:\n"),
        )),
    );
    build(&on);
    let index = read(&on, "index.html");
    assert!(index.contains("script-src 'self' https://static.cloudflareinsights.com;"));
    assert!(index.contains("connect-src https://cloudflareinsights.com;"));
    assert!(index.contains(&format!(
        "<script type='module' src='https://static.cloudflareinsights.com/beacon.min.js' data-cf-beacon='{{\"token\": \"{token}\"}}'></script>"
    )));
    assert!(index.contains("No cookies. Anonymous page-view statistics"));
    assert_eq!(site_codes(&on), Vec::<String>::new());

    // another outside host fails even with the option on
    let path = on.join("out/index.html");
    fs::write(
        &path,
        index.replacen(
            "</body>",
            "<script src=\"https://evil.example/x.js\"></script></body>",
            1,
        ),
    )
    .unwrap();
    let found = site_codes(&on);
    assert!(
        found.iter().any(|c| c == "site-external"),
        "an outside host must be refused: {found:?}"
    );

    // off: no beacon, no host, and the beacon snippet is refused
    let off = scratch("beacon-off", None);
    build(&off);
    let plain = read(&off, "index.html");
    assert!(!plain.contains("cloudflare"));
    assert!(!plain.contains("No cookies"));
    let snippet = format!(
        "<script type='module' src='https://static.cloudflareinsights.com/beacon.min.js' data-cf-beacon='{{\"token\": \"{token}\"}}'></script></body>"
    );
    fs::write(off.join("out/index.html"), plain.replacen("</body>", &snippet, 1)).unwrap();
    let found = site_codes(&off);
    assert!(
        found.iter().any(|c| c == "site-external"),
        "the beacon must be refused when off: {found:?}"
    );
}

#[test]
fn the_same_sources_give_the_same_bytes_and_match_the_committed_output() {
    let a = build(&scratch("det-a", None));
    let b = build(&scratch("det-b", None));
    let committed = fixture().join("public");
    for f in FILES {
        let bytes = fs::read(a.join(f)).unwrap();
        assert_eq!(bytes, fs::read(b.join(f)).unwrap(), "{f} differs between builds");
        assert_eq!(
            bytes,
            fs::read(committed.join(f)).unwrap(),
            "{f} differs from fixtures/site/public"
        );
    }
}

#[test]
fn a_site_with_a_chart_and_a_diagram_builds_and_passes_the_site_rules() {
    let blocks = concat!(
        "      - chart:\n",
        "          kind: bar\n",
        "          title: {en: Counts}\n",
        "          summary: {en: One bar.}\n",
        "          rows:\n",
        "            - {name: a, n: 1}\n",
        "          x: {field: name, label: {en: Name}}\n",
        "          y: {field: n, label: {en: N}}\n",
        "      - diagram:\n",
        "          svg: pickup.svg\n",
        "          title: {en: Pickup}\n",
        "          summary: {en: How a parcel is picked up.}\n",
        "      - heading: {level: 3, text: {en: Reference}, icon: list}\n",
    );
    let dir = scratch(
        "drawings",
        Some((
            "      - heading: {level: 3, text: {en: Reference}, icon: list}\n",
            blocks,
        )),
    );
    let svg = fixture().join("../diagrams/diagrams/pickup.svg");
    fs::copy(svg, dir.join("pickup.svg")).unwrap();
    build(&dir);
    assert_eq!(site_codes(&dir), Vec::<String>::new());
    let index = read(&dir, "index.html");
    let css = read(&dir, "site.css");
    assert!(
        !index.contains("application/json"),
        "the static chart needs no data block"
    );
    assert!(
        !read(&dir, "site.js").contains("chart-print"),
        "no script copies the static drawing for print"
    );
    for value in ["fill:var(--ui-chart-1, #0072b2)", "fill:none"] {
        assert!(index.contains(&format!(r#"data-sx="{value}""#)), "{value}");
        assert!(
            css.contains(&format!(r#"[data-sx="{value}"]{{{value} !important}}"#)),
            "{value}"
        );
    }
}
