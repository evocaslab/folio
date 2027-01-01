//! The `diagram` block: an SVG that Atlas rendered, cleaned so that it can be written into the page.
//!
//! The SVG is untrusted input. It is parsed as XML (no document type) and written again from allow lists: unknown
//! elements and attributes are left out, so are event handlers, every `href`, `url()` of anything but an element of
//! the same picture, and `foreignObject`. The only script a picture may carry is Atlas's own, byte for byte as
//! vendored here; any other one fails the build. The page gets one copy of it from folio, never from the SVG.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::LazyLock;

use roxmltree::{Document, Node, ParsingOptions};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::Text;

/// Atlas's script of an interactive SVG, as each picture carries it (vendored: `scripts/atlas-vendor.sh`).
pub const ATLAS_SCRIPT: &str = include_str!("../assets/atlas/interactive.js");
/// Atlas's style of an interactive SVG (vendored); one copy serves a page.
pub const ATLAS_STYLE: &str = include_str!("../assets/atlas/interactive.css");

/// The Atlas release the script and style come from: pictures rendered by another release may be refused.
const ATLAS_RELEASE: &str = "v0.2.0";

/// How [`ATLAS_SCRIPT`] starts: it takes the SVG that holds it.
const OWN_SVG: &str = "(function () {\n  var sc = document.currentScript;\n  var svg = sc && sc.ownerSVGElement;\n  if (!svg || svg.__atlas) return;\n";
/// How the page run starts instead: every marked SVG of the page that is not started yet.
const EVERY_SVG: &str = "Array.prototype.forEach.call(document.querySelectorAll(\"svg[data-atlas]\"), function (svg) {\n  if (svg.__atlas) return;\n";

/// [`ATLAS_SCRIPT`] for a page: one copy, placed after the pictures, starts each `svg[data-atlas]` on its own. The
/// same derivation as Atlas's `interactive::PAGE_SCRIPT`.
pub static ATLAS_PAGE_SCRIPT: LazyLock<String> = LazyLock::new(|| {
    let body = ATLAS_SCRIPT.replacen(OWN_SVG, EVERY_SVG, 1);
    match body.trim_end().strip_suffix("})();") {
        Some(open) => format!("{open}}});\n"),
        None => body,
    }
});

/// A `diagram` block. Not inside a split: its texts carry every language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Diagram {
    /// The SVG file, inside the page folder: `evocaslab-atlas render <view> --format svg --interactive --id-prefix <name>`, with Atlas v0.2.0.
    pub svg: String,
    /// The diagram's name, the start of its caption.
    pub title: Text,
    /// One sentence saying what the picture shows, for those who do not see it.
    pub summary: Text,
    /// The text of the SVG file; filled by the loader, never written in the spec.
    #[serde(skip)]
    #[schemars(skip)]
    pub loaded: String,
}

/// A picture ready for the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanDiagram {
    /// The view's name (`data-atlas`).
    pub view: String,
    /// The `svg` element, without script and style.
    pub svg: String,
    /// The class of the element around it, which the rules of `css` are limited to.
    pub class: String,
    /// The picture's own colour rules (empty when it has none).
    pub css: String,
}

const SVG_NS: &str = "http://www.w3.org/2000/svg";
/// Far above any picture Atlas draws; bounds the recursion and the work on a hostile file.
const MAX_DEPTH: usize = 64;
const MAX_NODES: u32 = 100_000;

const ELEMENTS: [&str; 15] = [
    "circle", "defs", "desc", "ellipse", "g", "line", "marker", "path", "polygon", "polyline", "rect", "svg", "text",
    "title", "tspan",
];

const ATTRIBUTES: [&str; 62] = [
    "aria-describedby",
    "aria-hidden",
    "aria-label",
    "aria-labelledby",
    "aria-pressed",
    "class",
    "cx",
    "cy",
    "d",
    "display",
    "dominant-baseline",
    "dx",
    "dy",
    "fill",
    "fill-opacity",
    "fill-rule",
    "font-family",
    "font-size",
    "font-style",
    "font-weight",
    "height",
    "id",
    "marker-end",
    "marker-mid",
    "marker-start",
    "markerHeight",
    "markerUnits",
    "markerWidth",
    "opacity",
    "orient",
    "paint-order",
    "points",
    "preserveAspectRatio",
    "r",
    "refX",
    "refY",
    "role",
    "rx",
    "ry",
    "stroke",
    "stroke-dasharray",
    "stroke-dashoffset",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-opacity",
    "stroke-width",
    "style",
    "tabindex",
    "text-anchor",
    "text-decoration",
    "transform",
    "vector-effect",
    "viewBox",
    "width",
    "x",
    "x1",
    "x2",
    "y",
    "y1",
    "y2",
    "data-atlas",
    "data-atlas-id",
];

/// The other `data-*` names Atlas writes. Not every `data-*`: the page script finds its own controls by them.
const DATA: [&str; 20] = [
    "data-atlas-view",
    "data-b",
    "data-bus",
    "data-covered",
    "data-ctl",
    "data-depth",
    "data-dir",
    "data-from",
    "data-groups",
    "data-hops",
    "data-id",
    "data-lane",
    "data-mark",
    "data-n",
    "data-parent",
    "data-pause",
    "data-play",
    "data-source",
    "data-step",
    "data-to",
];

/// Properties a `style` attribute may set.
const STYLE_PROPERTIES: [&str; 10] = [
    "display",
    "fill",
    "fill-opacity",
    "opacity",
    "stroke",
    "stroke-dasharray",
    "stroke-linejoin",
    "stroke-opacity",
    "stroke-width",
    "text-anchor",
];

/// Clean the SVG text of one diagram.
///
/// # Errors
///
/// A sentence saying why the file cannot go into a page: not an XML document, a document type, not an Atlas
/// interactive SVG, nested too deeply, or a script that is not Atlas's.
pub fn clean_svg(text: &str) -> Result<CleanDiagram, String> {
    clean_svg_linked(text, &BTreeSet::new())
}

/// The id of the figure that holds the picture of `view`.
#[must_use]
pub fn diagram_anchor(view: &str) -> String {
    format!("diagram-{view}")
}

/// The view name of an Atlas SVG, when the text is one.
#[must_use]
pub fn view_of(text: &str) -> Option<String> {
    let options = ParsingOptions {
        nodes_limit: MAX_NODES,
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(text, options).ok()?;
    doc.root_element().attribute("data-atlas").map(str::to_owned)
}

/// [`clean_svg`], and each box whose inside view (`data-atlas-view`) is one of `views` written as a link to that
/// view's figure, so it works without script.
///
/// # Errors
///
/// As [`clean_svg`].
pub fn clean_svg_linked(text: &str, views: &BTreeSet<String>) -> Result<CleanDiagram, String> {
    let options = ParsingOptions {
        nodes_limit: MAX_NODES,
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(text, options).map_err(|e| format!("not a plain SVG document: {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NS) {
        return Err("the root element is not an SVG `svg`".to_owned());
    }
    let Some(view) = root.attribute("data-atlas").map(str::to_owned) else {
        return Err(
            "not an Atlas interactive SVG: render it with `atlas render <view> --format svg --interactive --id-prefix <name>`"
                .to_owned(),
        );
    };
    let mut sheets = Vec::new();
    for node in root.descendants().filter(Node::is_element) {
        if node.ancestors().count() > MAX_DEPTH {
            return Err(format!("elements are nested more than {MAX_DEPTH} deep"));
        }
        match node.tag_name().name() {
            "script" if node.attributes().len() != 0 || text_of(node) != ATLAS_SCRIPT => {
                return Err(format!(
                    "it holds a script that is not Atlas's interactive script of this folio (render it with Atlas \
                     {ATLAS_RELEASE}, or remove the script)"
                ));
            }
            "style" => {
                let css = text_of(node);
                if css != ATLAS_STYLE {
                    sheets.extend(rules(&css));
                }
            }
            _ => {}
        }
    }
    let class = class_of(&sheets);
    let css = stylesheet(&sheets, &class);
    let mut svg = String::with_capacity(text.len());
    let links: BTreeSet<&str> = views.iter().map(String::as_str).filter(|v| *v != view).collect();
    write_element(root, true, &links, &mut svg);
    Ok(CleanDiagram { view, svg, class, css })
}

fn text_of(node: Node<'_, '_>) -> String {
    node.children().filter(Node::is_text).filter_map(|c| c.text()).collect()
}

fn escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// Depth is already bounded by [`MAX_DEPTH`].
fn write_element(node: Node<'_, '_>, root: bool, links: &BTreeSet<&str>, out: &mut String) {
    let mut name = node.tag_name().name();
    if node.tag_name().namespace() != Some(SVG_NS) || !ELEMENTS.contains(&name) || (name == "svg") != root {
        return;
    }
    // a box with its inside view on the page is a link, not a button: the `g` becomes an `a`
    let target = node
        .attribute("data-atlas-view")
        .filter(|v| name == "g" && links.contains(v));
    if target.is_some() {
        name = "a";
    }
    let _ = write!(out, "<{name}");
    if let Some(view) = target {
        out.push_str(" href=\"#");
        escape(&diagram_anchor(view), out);
        out.push('"');
    }
    for a in node.attributes() {
        let attr = a.name();
        if a.namespace().is_some() || !(ATTRIBUTES.contains(&attr) || DATA.contains(&attr)) {
            continue;
        }
        if target.is_some() && matches!(attr, "role" | "tabindex") {
            continue;
        }
        let value = match attr {
            // Atlas finds its boxes by `g.node` or this class
            "class" if target.is_some() => format!("{} atlas-node", a.value()),
            // a picture with focusable parts is a group: `img` would hide them from a screen reader
            "role" if root && a.value() == "img" => "group".to_owned(),
            "style" if root => continue,
            "style" => declarations(a.value(), &STYLE_PROPERTIES),
            _ if attr.starts_with("data-") || attr == "aria-label" => a.value().to_owned(),
            _ if safe_value(a.value()) => a.value().to_owned(),
            _ => continue,
        };
        let _ = write!(out, " {attr}=\"");
        escape(&value, out);
        out.push('"');
    }
    out.push('>');
    let texts = matches!(name, "text" | "tspan" | "title" | "desc");
    for child in node.children() {
        if child.is_element() {
            // `title` and `desc` hold text only: in HTML their children would be read as HTML
            if !matches!(name, "title" | "desc") {
                write_element(child, false, links, out);
            }
        } else if texts && let Some(t) = child.text().filter(|_| child.is_text()) {
            escape(t, out);
        }
    }
    let _ = write!(out, "</{name}>");
}

/// A presentation attribute is read as CSS: no escapes, no comments, and `url()` only of an id in the document.
fn safe_value(value: &str) -> bool {
    if value.contains(['\\', '@']) || value.contains("/*") {
        return false;
    }
    if !value.to_ascii_lowercase().contains("url") || !value.contains('(') {
        return true;
    }
    value
        .strip_prefix("url(#")
        .and_then(|v| v.strip_suffix(')'))
        .is_some_and(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)))
}

/// The declarations of `text` that set one of `properties` to a plain value (no functions, so no `url()`).
fn declarations(text: &str, properties: &[&str]) -> String {
    let mut out = String::new();
    for declaration in text.split(';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let (property, value) = (property.trim(), value.trim());
        let plain = !value.is_empty()
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || " #.,%-!".contains(c));
        if plain && properties.contains(&property) {
            if !out.is_empty() {
                out.push(';');
            }
            let _ = write!(out, "{property}:{value}");
        }
    }
    out
}

const LIGHT_GUARD: &str = r#":root:not([data-theme="light"]) "#;
const DARK_ROOT: &str = r#":root[data-theme="dark"] "#;

/// One colour rule of a picture's own `style`.
#[derive(Debug)]
struct Rule {
    /// Inside `@media (prefers-color-scheme: dark)`.
    dark_media: bool,
    selector: String,
    declarations: String,
}

/// The colour rules of `css`: plain selectors, paint properties, and no at-rule but the dark colour scheme. A sheet
/// with escapes or comments is left out whole.
fn rules(css: &str) -> Vec<Rule> {
    let mut out = Vec::new();
    if !css.contains('\\') && !css.contains("/*") {
        parse(css, false, &mut out);
    }
    out
}

/// The text of a block up to its matching `}`, and what follows it.
fn block(text: &str) -> Option<(&str, &str)> {
    let mut depth = 1_usize;
    for (at, c) in text.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            let (inner, rest) = text.split_at_checked(at)?;
            return Some((inner, rest.strip_prefix('}')?));
        }
    }
    None
}

fn parse(mut css: &str, dark_media: bool, out: &mut Vec<Rule>) {
    while let Some((head, rest)) = css.split_once('{') {
        let Some((body, after)) = block(rest) else {
            return;
        };
        css = after;
        let head = head.trim();
        if let Some(condition) = head.strip_prefix("@media") {
            let condition: String = condition.split_whitespace().collect();
            if !dark_media && condition == "(prefers-color-scheme:dark)" {
                parse(body, true, out);
            }
            continue;
        }
        let declarations = declarations(body, &STYLE_PROPERTIES);
        if declarations.is_empty() || body.contains('{') {
            continue;
        }
        for selector in head.split(',').map(str::trim).filter(|s| plain_selector(s)) {
            out.push(Rule {
                dark_media,
                selector: selector.to_owned(),
                declarations: declarations.clone(),
            });
        }
    }
}

/// No sibling combinators (they could reach out of the picture), no `@`, `;` or `/`, and balanced brackets.
fn plain_selector(s: &str) -> bool {
    let count = |c: char| s.chars().filter(|&x| x == c).count();
    !s.is_empty()
        && !s.starts_with('>')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || " .#[]=\"-_>:()".contains(c))
        && count('(') == count(')')
        && count('[') == count(']')
        && count('"') % 2 == 0
}

fn class_of(rules: &[Rule]) -> String {
    let mut hash = Sha256::new();
    for r in rules {
        hash.update(format!("{}|{}|{}\n", r.dark_media, r.selector, r.declarations));
    }
    let mut class = "d-".to_owned();
    for byte in hash.finalize().iter().take(4) {
        let _ = write!(class, "{byte:02x}");
    }
    class
}

/// The rules limited to the pictures of `class` and following the page's theme switch: `data-theme` on the root wins
/// over the system's scheme, and print is light.
fn stylesheet(rules: &[Rule], class: &str) -> String {
    let scoped = |selector: &str| {
        let root_svg = selector
            .strip_prefix("svg")
            .is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'));
        if root_svg {
            format!(":where(.{class}) {selector}")
        } else {
            format!(":where(.{class} svg) {selector}")
        }
    };
    let (mut dark, mut chosen, mut always) = (String::new(), String::new(), String::new());
    for r in rules {
        let d = &r.declarations;
        let (guard, selector) = if let Some(s) = r.selector.strip_prefix(LIGHT_GUARD) {
            (LIGHT_GUARD, s)
        } else if let Some(s) = r.selector.strip_prefix(DARK_ROOT) {
            (DARK_ROOT, s)
        } else {
            ("", r.selector.as_str())
        };
        let selector = scoped(selector);
        match (r.dark_media, guard) {
            (true, "") => {
                // `:where` keeps the rule's specificity, so Atlas's highlight rules still win
                let _ = writeln!(dark, ":where({}) {selector}{{{d}}}", LIGHT_GUARD.trim_end());
                let _ = writeln!(chosen, ":where({}) {selector}{{{d}}}", DARK_ROOT.trim_end());
            }
            (true, _) => {
                let _ = writeln!(dark, "{guard}{selector}{{{d}}}");
            }
            (false, DARK_ROOT) => {
                let _ = writeln!(chosen, "{guard}{selector}{{{d}}}");
            }
            (false, _) => {
                let _ = writeln!(always, "{guard}{selector}{{{d}}}");
            }
        }
    }
    let mut out = always;
    if !dark.is_empty() {
        let _ = write!(out, "@media screen and (prefers-color-scheme:dark){{\n{dark}}}\n");
    }
    if !chosen.is_empty() {
        let _ = write!(out, "@media screen{{\n{chosen}}}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;

    fn svg(inner: &str) -> String {
        format!(r#"<svg xmlns="{SVG_NS}" xmlns:xlink="http://www.w3.org/1999/xlink" data-atlas="t">{inner}</svg>"#)
    }

    fn atlas_script() -> String {
        format!("<script><![CDATA[{ATLAS_SCRIPT}]]></script>")
    }

    #[test]
    fn atlas_script_and_style_are_taken_out() {
        let clean = clean_svg(&svg(&format!("<g/><style>{ATLAS_STYLE}</style>{}", atlas_script()))).unwrap();
        assert_eq!(clean.svg, r#"<svg data-atlas="t"><g></g></svg>"#);
        assert_eq!(clean.css, "");
    }

    #[test]
    fn any_other_script_is_an_error() {
        for hostile in [
            "<script>alert(1)</script>".to_owned(),
            format!("<script>{} </script>", "alert(1)"),
            format!(r#"<script href="https://evil.example/x.js"><![CDATA[{ATLAS_SCRIPT}]]></script>"#),
            format!("<script><![CDATA[{ATLAS_SCRIPT};alert(1)]]></script>"),
            "<g><foreignObject><script xmlns=\"http://www.w3.org/1999/xhtml\">alert(1)</script></foreignObject></g>"
                .to_owned(),
            r#"<script xlink:href="x.js"/>"#.to_owned(),
        ] {
            let err = clean_svg(&svg(&hostile)).unwrap_err();
            assert!(err.contains("script that is not Atlas's"), "{hostile}: {err}");
        }
    }

    #[test]
    fn handlers_references_and_foreign_content_are_left_out() {
        let clean = clean_svg(&svg(concat!(
            r#"<g onload="alert(1)" onclick="alert(2)" data-setlang="x" data-tab="y" style="fill:url(https://evil.example/a)">"#,
            r#"<a href="https://evil.example/"><text>in a link</text></a>"#,
            r#"<use xlink:href="javascript:alert(3)"/><image href="https://evil.example/i.png"/>"#,
            r#"<rect href="javascript:alert(4)" xlink:href="https://evil.example/" fill="url(https://evil.example/f)""#,
            r#" stroke="u\72l(https://evil.example/s)" filter="url(#f)"/>"#,
            r##"<path marker-end="url(#head)" style="stroke:#000;fill:URL('https://evil.example/p')"/>"##,
            r#"<foreignObject><iframe xmlns="http://www.w3.org/1999/xhtml" src="https://evil.example/"/></foreignObject>"#,
            r#"<title>a &lt;b&gt;<img src="https://evil.example/t"/></title>"#,
            "<style>@import url(https://evil.example/c.css); rect{background:url(https://evil.example/b)}</style>",
            "</g><?xml-stylesheet href=\"https://evil.example/\"?><!-- https://evil.example/ -->",
        )))
        .unwrap();
        for gone in [
            "evil",
            "alert",
            "javascript",
            "onload",
            "onclick",
            "data-setlang",
            "data-tab",
            "href",
            "foreign",
            "iframe",
            "import",
            "img",
        ] {
            assert!(
                !clean.svg.contains(gone) && !clean.css.contains(gone),
                "{gone}: {}\n{}",
                clean.svg,
                clean.css
            );
        }
        assert!(
            clean
                .svg
                .contains(r#"<path marker-end="url(#head)" style="stroke:#000"></path>"#),
            "{}",
            clean.svg
        );
        assert!(clean.svg.contains("<title>a &lt;b&gt;</title>"), "{}", clean.svg);
    }

    #[test]
    fn documents_that_are_not_atlas_svg_are_errors() {
        let bomb =
            r#"<!DOCTYPE svg [<!ENTITY a "aaaa">]><svg xmlns="http://www.w3.org/2000/svg" data-atlas="t">&a;</svg>"#;
        let deep = svg(&format!("{}{}", "<g>".repeat(20_000), "</g>".repeat(20_000)));
        for (text, want) in [
            ("<html></html>", "root element"),
            (r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#, "--interactive"),
            ("<svg", "not a plain SVG"),
            (bomb, "not a plain SVG"),
            (deep.as_str(), "nested"),
        ] {
            let err = clean_svg(text).unwrap_err();
            assert!(err.contains(want), "{err}");
        }
    }

    #[test]
    fn colour_rules_are_scoped_and_follow_the_theme_switch() {
        let clean = clean_svg(&svg(concat!(
            "<style>@media (prefers-color-scheme: dark){.f-bg{fill:#000;}}</style>",
            r##"<style>@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) svg>rect[fill="#FFF"]{fill:#111}}"##,
            r#":root[data-theme="dark"] .node{stroke:#222}</style>"#,
            "<style>rect ~ p{fill:#333} body{position:fixed} @font-face{src:url(x)} a\\{fill:#444}</style>",
        )))
        .unwrap();
        let c = format!(".{}", clean.class);
        for want in [
            format!(r#":where(:root:not([data-theme="light"])) :where({c} svg) .f-bg{{fill:#000}}"#),
            format!(r#":where(:root[data-theme="dark"]) :where({c} svg) .f-bg{{fill:#000}}"#),
            format!(r##":root:not([data-theme="light"]) :where({c}) svg>rect[fill="#FFF"]{{fill:#111}}"##),
            format!(r#":root[data-theme="dark"] :where({c} svg) .node{{stroke:#222}}"#),
        ] {
            assert!(clean.css.contains(&want), "{want}\n{}", clean.css);
        }
        for gone in ["~", "position", "font-face", "#444"] {
            assert!(!clean.css.contains(gone), "{gone}: {}", clean.css);
        }
    }

    #[test]
    fn page_script_starts_every_marked_svg() {
        assert!(ATLAS_PAGE_SCRIPT.contains(EVERY_SVG));
        assert!(!ATLAS_PAGE_SCRIPT.contains("currentScript"));
        assert!(ATLAS_PAGE_SCRIPT.ends_with("});\n"));
    }

    #[test]
    fn fixture_pictures_are_rendered_by_the_named_atlas_release() {
        let manifest = include_str!("../assets/atlas/MANIFEST");
        assert!(manifest.contains(&format!("release {ATLAS_RELEASE}\n")));
        for svg in [
            include_str!("../../../fixtures/diagrams/diagrams/containers.svg"),
            include_str!("../../../fixtures/diagrams/diagrams/pickup.svg"),
        ] {
            clean_svg(svg).unwrap();
        }
    }

    #[test]
    fn vendored_atlas_files_match_their_manifest() {
        let manifest = include_str!("../assets/atlas/MANIFEST");
        let files: [(&str, &str); 4] = [
            ("LICENSE-APACHE", include_str!("../assets/atlas/LICENSE-APACHE")),
            ("LICENSE-MIT", include_str!("../assets/atlas/LICENSE-MIT")),
            ("interactive.css", ATLAS_STYLE),
            ("interactive.js", ATLAS_SCRIPT),
        ];
        for (name, text) in files {
            let mut hex = String::new();
            for byte in Sha256::digest(text.as_bytes()) {
                let _ = write!(hex, "{byte:02x}");
            }
            assert!(
                manifest.contains(&format!("{hex}  {name}\n")),
                "{name} differs from MANIFEST"
            );
        }
    }
}
