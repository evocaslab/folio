//! Fragments: a pre-rendered HTML part (`<id>.fragment.html`) with its manifest (`<id>.fragment.json`,
//! `folio_fragment: 1`), included into a tab with the `include` block.
//!
//! The format is folio's; brandforge emits it. folio never rewrites a fragment's markup: it checks that the HTML has no
//! script, that every id carries the `<id>-` prefix, that in-fragment links resolve and that the listed sections exist,
//! and it picks whole `<section id=…>` elements when an include names `sections`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::Text;

/// The manifest version this folio reads.
pub const FRAGMENT_VERSION: u32 = 1;

/// The tool that wrote a fragment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generator {
    /// Tool name, such as `brandforge`.
    pub name: String,
    /// Tool version.
    pub version: String,
}

/// One section of a fragment: a `<section id=…>` element in its HTML.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FragmentSection {
    /// Element id, with the fragment prefix (`brand-colours`).
    pub id: String,
    /// Title per language, for the table of contents.
    pub title: Text,
    /// Heading level of the section's own heading.
    pub level: u8,
}

/// A font file the fragment uses; folio inlines each file once per page, by hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FontRef {
    /// CSS `font-family`.
    pub family: String,
    /// CSS `font-weight`: one number, or `"100 900"` for a variable font.
    pub weight: FontWeight,
    /// CSS `font-style`; `normal` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// The `.woff2` file, relative to the page folder.
    pub file: String,
    /// Lower-case hex SHA-256 of the file.
    pub sha256: String,
    /// CSS `unicode-range` of a subset file, such as `U+0000-00FF, U+0400-045F`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unicode_range: Option<String>,
}

/// The weight of a font file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FontWeight {
    /// One weight, `400`.
    One(u16),
    /// The range a variable font covers, `"100 900"`.
    Range(String),
}

impl FontWeight {
    /// The value of the CSS `font-weight` descriptor; `None` unless each weight is in 1..=1000 and a range ascends.
    #[must_use]
    pub fn css(&self) -> Option<String> {
        let valid = |w: &u16| (1..=1000).contains(w);
        match self {
            Self::One(w) => valid(w).then(|| w.to_string()),
            Self::Range(range) => {
                let (from, to) = range.split_once(' ')?;
                let (from, to) = (from.parse().ok()?, to.parse().ok()?);
                (valid(&from) && valid(&to) && from <= to).then(|| format!("{from} {to}"))
            }
        }
    }
}

/// Whether `s` is a CSS `unicode-range` list: `U+26`, `U+0000-00FF` or `U+4??`, separated by commas.
fn is_unicode_range(s: &str) -> bool {
    let code = |hex: &str| {
        ((1..=6).contains(&hex.len()) && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| u32::from_str_radix(hex, 16).ok())
            .flatten()
            .filter(|c| *c <= 0x0010_FFFF)
    };
    s.split(',').all(|part| {
        let Some(part) = part
            .trim()
            .strip_prefix("U+")
            .or_else(|| part.trim().strip_prefix("u+"))
        else {
            return false;
        };
        if let Some((from, to)) = part.split_once('-') {
            matches!((code(from), code(to)), (Some(a), Some(b)) if a <= b)
        } else if part.ends_with('?') {
            // `4??` stands for 400-4FF.
            part.len() <= 6 && code(&part.replace('?', "F")).is_some() && !part.trim_end_matches('?').contains('?')
        } else {
            code(part).is_some()
        }
    })
}

/// A file the fragment was built from, with its hash at build time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRef {
    /// Path relative to the page folder.
    pub path: String,
    /// Lower-case hex SHA-256 of the file when the fragment was built.
    pub sha256: String,
}

/// `<id>.fragment.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Manifest version; must be [`FRAGMENT_VERSION`].
    pub folio_fragment: u32,
    /// Fragment id: the file stem and the prefix of every id in the HTML.
    pub id: String,
    /// The tool that wrote it.
    pub generator: Generator,
    /// Content languages; must equal the page's.
    pub languages: Vec<String>,
    /// Title per language.
    pub title: Text,
    /// Attribute that marks per-language content (`data-lang`).
    pub lang_attr: String,
    /// Attribute that carries the theme (`data-theme`).
    pub theme_attr: String,
    /// Level of the fragment's top headings (3 to 6: the tab panel holds the `h2`).
    pub heading_base: u8,
    /// Sections in order.
    pub sections: Vec<FragmentSection>,
    /// Optional CSS file with the fragment's tokens, relative to the page folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "tokens_css")]
    pub style_file: Option<String>,
    /// Fonts by hash.
    #[serde(default)]
    pub fonts: Vec<FontRef>,
    /// Source files with their hashes.
    #[serde(default)]
    pub sources: Vec<SourceRef>,
}

/// A loaded fragment: manifest, HTML, tokens CSS and font bytes (already checked against their hashes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    /// The manifest.
    pub manifest: Manifest,
    /// The HTML.
    pub html: String,
    /// The tokens CSS, empty when the manifest names none.
    pub style_css: String,
    /// Font bytes by `sha256`.
    pub fonts: BTreeMap<String, Vec<u8>>,
}

/// One start tag of an HTML text: its lower-case name, its attributes and its byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// Lower-case tag name.
    pub name: String,
    /// Attributes in order, names lower-case, values as written (entities not decoded).
    pub attrs: Vec<(String, String)>,
    /// Byte offset of the `<`.
    pub start: usize,
    /// Byte offset just after the `>`.
    pub end: usize,
}

impl Tag {
    /// The value of attribute `name`.
    #[must_use]
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

/// Every start tag in `html`, in order. Comments, doctypes and end tags are skipped; good enough for generated
/// fragments, not a general HTML parser.
#[must_use]
pub fn start_tags(html: &str) -> Vec<Tag> {
    tags(html)
        .into_iter()
        .filter_map(|(closing, tag)| (!closing).then_some(tag))
        .collect()
}

/// Every tag in `html`, in order, each with whether it is an end tag; comments and raw text hold none.
fn tags(html: &str) -> Vec<(bool, Tag)> {
    let bytes = html.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(off) = html.get(i..).and_then(|s| s.find('<')) {
        let start = i + off;
        let rest = html.get(start..).unwrap_or_default();
        if rest.starts_with("<!--") {
            i = start + comment_len(rest);
            continue;
        }
        let Some(&next) = bytes.get(start + 1) else { break };
        // An end tag's quoted attributes may hold `<` and `>`: step over the whole tag.
        if next == b'/' && bytes.get(start + 2).is_some_and(u8::is_ascii_alphabetic) {
            let (tag, end) = parse_tag(html, start + 1, &mut Vec::new());
            out.push((true, tag));
            i = end;
            continue;
        }
        // `<!x`, `<?` and `</ ` open a comment that the first `>` ends.
        if matches!(next, b'!' | b'?' | b'/') {
            i = rest.find('>').map_or(html.len(), |e| start + e + 1);
            continue;
        }
        if !next.is_ascii_alphabetic() {
            i = start + 1;
            continue;
        }
        let (tag, end) = parse_tag(html, start, &mut Vec::new());
        i = if is_raw_text(&tag.name) {
            let close = raw_text_end(html, end, &tag.name);
            if close < html.len() {
                parse_tag(html, close - tag.name.len() - 1, &mut Vec::new()).1
            } else {
                close
            }
        } else {
            end
        };
        out.push((false, tag));
    }
    out
}

/// The elements whose content a browser reads as text, outside `<svg>` and `<math>`.
fn is_raw_text(name: &str) -> bool {
    matches!(
        name,
        "textarea" | "title" | "style" | "script" | "xmp" | "noembed" | "noframes"
    )
}

/// The length of the comment that `rest` starts with (`<!--`), as a browser ends it: at `-->` (also `<!-->` and
/// `<!--->`) or at `--!>`; the whole of `rest` when it never ends.
fn comment_len(rest: &str) -> usize {
    let plain = rest.get(2..).and_then(|s| s.find("-->")).map(|e| e + 2 + 3);
    let bang = rest.get(4..).and_then(|s| s.find("--!>")).map(|e| e + 4 + 4);
    plain.into_iter().chain(bang).min().unwrap_or(rest.len())
}

/// In raw text and RCDATA, a comment opener is text. Only the matching end tag
/// resumes normal scanning, and its name must end at an HTML delimiter.
fn raw_text_end(html: &str, start: usize, name: &str) -> usize {
    let rest = html.get(start..).unwrap_or_default();
    for (offset, _) in rest.match_indices("</") {
        let from = offset + 2;
        let end = from + name.len();
        if rest.get(from..end).is_some_and(|s| s.eq_ignore_ascii_case(name))
            && rest
                .as_bytes()
                .get(end)
                .is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>'))
        {
            return start + end;
        }
    }
    html.len()
}

/// Byte offset of each attribute value of the start tag at `start`, in the order of [`Tag::attrs`]; an attribute
/// with no `=` has `usize::MAX`.
pub(crate) fn value_starts(html: &str, start: usize) -> Vec<usize> {
    let mut starts = Vec::new();
    parse_tag(html, start, &mut starts);
    starts
}

/// Parse the start tag at `start` (which is a `<` followed by a letter).
fn parse_tag(html: &str, start: usize, starts: &mut Vec<usize>) -> (Tag, usize) {
    let bytes = html.as_bytes();
    let at = |k: usize| bytes.get(k).copied();
    let mut k = start + 1;
    while at(k).is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b'/' | b'>')) {
        k += 1;
    }
    let name = html.get(start + 1..k).unwrap_or_default().to_ascii_lowercase();
    let mut attrs = Vec::new();
    loop {
        while at(k).is_some_and(|c| c.is_ascii_whitespace() || c == b'/') {
            k += 1;
        }
        match at(k) {
            None => break,
            Some(b'>') => {
                k += 1;
                break;
            }
            Some(_) => {}
        }
        let n0 = k;
        while at(k).is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b'=' | b'>' | b'/')) {
            k += 1;
        }
        let attr = html.get(n0..k).unwrap_or_default().to_ascii_lowercase();
        if attr.is_empty() {
            k += 1;
            continue;
        }
        while at(k).is_some_and(|c| c.is_ascii_whitespace()) {
            k += 1;
        }
        let mut value = String::new();
        let mut value_start = usize::MAX;
        if at(k) == Some(b'=') {
            k += 1;
            while at(k).is_some_and(|c| c.is_ascii_whitespace()) {
                k += 1;
            }
            if let Some(q @ (b'"' | b'\'')) = at(k) {
                let v0 = k + 1;
                value_start = v0;
                let close = html
                    .get(v0..)
                    .and_then(|s| s.find(char::from(q)))
                    .map_or(html.len(), |e| v0 + e);
                html.get(v0..close).unwrap_or_default().clone_into(&mut value);
                k = close + 1;
            } else {
                let v0 = k;
                value_start = v0;
                while at(k).is_some_and(|c| !c.is_ascii_whitespace() && c != b'>') {
                    k += 1;
                }
                html.get(v0..k).unwrap_or_default().clone_into(&mut value);
            }
        }
        attrs.push((attr, value));
        starts.push(value_start);
    }
    let end = k.min(html.len());
    (
        Tag {
            name,
            attrs,
            start,
            end,
        },
        end,
    )
}

/// Every problem with one fragment against the page languages, as messages (the caller adds the path).
#[must_use]
pub fn fragment_problems(include_id: &str, frag: &Fragment, page_langs: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    if frag.style_css.to_ascii_lowercase().contains("</style") {
        out.push("fragment CSS must not contain </style".to_owned());
    }
    manifest_problems(include_id, &frag.manifest, page_langs, &mut out);
    let tags = start_tags(&frag.html);
    html_problems(&frag.manifest, &tags, &mut out);
    foreign_content_problems(&frag.html, &tags, &mut out);
    section_problems(&frag.manifest, &tags, page_langs, &mut out);
    font_problems(&frag.manifest, &mut out);
    out
}

/// Version, id, attribute names, heading base and languages of the manifest.
fn manifest_problems(include_id: &str, m: &Manifest, page_langs: &[&str], out: &mut Vec<String>) {
    if m.folio_fragment != FRAGMENT_VERSION {
        out.push(format!(
            "manifest version {} is not supported, expected {FRAGMENT_VERSION}",
            m.folio_fragment
        ));
    }
    if m.id != include_id {
        out.push(format!(
            "manifest id {} does not match the file name {include_id}",
            m.id
        ));
    }
    let attr_ok = m
        .lang_attr
        .strip_prefix("data-")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
    if !attr_ok {
        out.push(format!("lang_attr {:?} must be a data- attribute name", m.lang_attr));
    }
    if m.theme_attr != "data-theme" {
        out.push(format!(
            "theme_attr {:?} must be data-theme (the attribute the page sets on its root)",
            m.theme_attr
        ));
    }
    if !(3..=6).contains(&m.heading_base) {
        out.push(format!("heading_base {} is outside 3..=6", m.heading_base));
    }
    let frag_langs: BTreeSet<&str> = m.languages.iter().map(String::as_str).collect();
    let want: BTreeSet<&str> = page_langs.iter().copied().collect();
    if frag_langs != want {
        out.push(format!(
            "languages {:?} differ from the page's {:?}",
            frag_langs.iter().collect::<Vec<_>>(),
            want.iter().collect::<Vec<_>>()
        ));
    }
}

/// Forbidden elements and attributes, id prefixes and uniqueness, and in-fragment links.
fn html_problems(m: &Manifest, tags: &[Tag], out: &mut Vec<String>) {
    let prefix = format!("{}-", m.id);
    let mut ids = BTreeSet::new();
    for tag in tags {
        if matches!(
            tag.name.as_str(),
            // noscript: a browser with scripting reads its content as text, one without reads it as markup
            "script" | "iframe" | "object" | "embed" | "base" | "meta" | "link" | "noscript"
        ) {
            out.push(format!("a <{}> element is not allowed in a fragment", tag.name));
        }
        if crate::urls::problem(tag, false).is_some() {
            out.push(format!("unsafe or external URL on <{}>", tag.name));
        }
        if let Some((name, _)) = tag.attrs.iter().find(|(n, _)| n.starts_with("on")) {
            out.push(format!(
                "event handler attribute {name} on <{}> is not allowed",
                tag.name
            ));
        }
        if let Some(id) = tag.attr("id") {
            if !id.starts_with(&prefix) {
                out.push(format!("id {id:?} does not start with the prefix {prefix:?}"));
            }
            if !ids.insert(id.to_owned()) {
                out.push(format!("id {id:?} is used twice"));
            }
        }
    }
    for tag in tags {
        if let Some(target) = tag.attr("href").and_then(|h| h.strip_prefix('#'))
            && !target.is_empty()
            && !ids.contains(target)
        {
            out.push(format!("link #{target} points to no id in the fragment"));
        }
    }
}

/// Inside `<svg>` and `<math>` a browser reads `<style>`, `<title>` and the other raw text elements as markup, and
/// ends `<![CDATA[` at `]]>`, not at the first `>`. The scanner does neither, so with such an element on the page
/// only content that reads the same both ways passes: no CDATA, and no `<` in raw text.
fn foreign_content_problems(html: &str, tags: &[Tag], out: &mut Vec<String>) {
    if !tags.iter().any(|t| matches!(t.name.as_str(), "svg" | "math")) {
        return;
    }
    if html.contains("<![CDATA[") {
        out.push("<![CDATA[ is not allowed in a fragment with <svg> or <math>".to_owned());
    }
    for tag in tags.iter().filter(|t| is_raw_text(&t.name)) {
        let end = raw_text_end(html, tag.end, &tag.name);
        let content = html.get(tag.end..end).unwrap_or_default();
        // when the element is closed, `content` ends with its `</name`
        let name_at = content.len().saturating_sub(tag.name.len() + 2);
        let closed = content
            .get(name_at..)
            .and_then(|s| s.strip_prefix("</"))
            .is_some_and(|s| s.eq_ignore_ascii_case(&tag.name));
        let text = if closed {
            content.get(..name_at).unwrap_or_default()
        } else {
            content
        };
        if text.contains('<') {
            out.push(format!(
                "\"<\" inside <{}> is not allowed in a fragment with <svg> or <math>",
                tag.name
            ));
        }
    }
}

/// Every listed section is prefixed, present as a `<section id>` and titled in every page language.
fn section_problems(m: &Manifest, tags: &[Tag], page_langs: &[&str], out: &mut Vec<String>) {
    let prefix = format!("{}-", m.id);
    for s in &m.sections {
        if !s.id.starts_with(&prefix) {
            out.push(format!(
                "section id {:?} does not start with the prefix {prefix:?}",
                s.id
            ));
        }
        if !tags
            .iter()
            .any(|t| t.name == "section" && t.attr("id") == Some(s.id.as_str()))
        {
            out.push(format!(
                "section {} is listed but no <section id={0:?}> is in the HTML",
                s.id
            ));
        }
        for lang in page_langs {
            if s.title.get(*lang).is_none_or(|t| t.trim().is_empty()) {
                out.push(format!("section {} has no title for language {lang}", s.id));
            }
        }
    }
}

/// Font hashes are valid and unique; family, style and weight are safe to write into CSS.
fn font_problems(m: &Manifest, out: &mut Vec<String>) {
    let mut hashes = BTreeSet::new();
    for f in &m.fonts {
        if !is_sha256_hex(&f.sha256) {
            out.push(format!("font {} has no valid lower-case hex sha256", f.file));
        }
        if !hashes.insert(f.sha256.as_str()) {
            out.push(format!("font {} is listed twice", f.file));
        }
        let plain_family = !f.family.trim().is_empty()
            && f.family
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'));
        if !plain_family {
            out.push(format!(
                "font family {:?} may hold only letters, digits, spaces, - and _",
                f.family
            ));
        }
        if !matches!(f.style.as_deref(), None | Some("normal" | "italic" | "oblique")) {
            out.push(format!(
                "font {} has a style other than normal, italic or oblique",
                f.file
            ));
        }
        if f.weight.css().is_none() {
            out.push(format!(
                "font {} has a weight that is not 1..=1000 or a range such as \"100 900\"",
                f.file
            ));
        }
        if f.unicode_range.as_deref().is_some_and(|r| !is_unicode_range(r)) {
            out.push(format!(
                "font {} has a unicode_range that is not a list such as \"U+0000-00FF, U+0131\"",
                f.file
            ));
        }
    }
}

/// Whether `s` is 64 lower-case hex digits.
#[must_use]
pub fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The outer HTML of the `<section id="…">` element with id `id`, nested sections included; `None` when absent or
/// unclosed.
#[must_use]
pub fn section_html<'a>(html: &'a str, id: &str) -> Option<&'a str> {
    let mut sections = tags(html).into_iter().filter(|(_, t)| t.name == "section");
    let open = sections.find(|(closing, t)| !closing && t.attr("id") == Some(id))?.1;
    let mut depth = 1_usize;
    for (closing, tag) in sections {
        if !closing {
            depth += 1;
            continue;
        }
        depth -= 1;
        if depth == 0 {
            // an end tag the text stops inside is not closed
            return html.get(open.start..tag.end).filter(|s| s.ends_with('>'));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

    fn frag(html: &str) -> Fragment {
        Fragment {
            manifest: Manifest {
                folio_fragment: 1,
                id: "brand".to_owned(),
                generator: Generator {
                    name: "test".to_owned(),
                    version: "0".to_owned(),
                },
                languages: vec!["en".to_owned()],
                title: [("en".to_owned(), "Brand".to_owned())].into(),
                lang_attr: "data-lang".to_owned(),
                theme_attr: "data-theme".to_owned(),
                heading_base: 3,
                sections: vec![FragmentSection {
                    id: "brand-colours".to_owned(),
                    title: [("en".to_owned(), "Colours".to_owned())].into(),
                    level: 3,
                }],
                style_file: None,
                fonts: vec![FontRef {
                    family: "Inter".to_owned(),
                    weight: FontWeight::One(400),
                    style: None,
                    unicode_range: None,
                    file: "inter.woff2".to_owned(),
                    sha256: HASH.to_owned(),
                }],
                sources: vec![],
            },
            html: html.to_owned(),
            style_css: String::new(),
            fonts: BTreeMap::new(),
        }
    }

    const GOOD: &str = r##"<section class="bk-book" id="brand-book"><section id="brand-colours"><h3>Colours</h3><a href="#brand-colours">x</a></section></section>"##;

    #[test]
    fn an_img_may_carry_an_embedded_image_and_nothing_else_may_use_data() {
        for src in [
            "data:image/svg+xml;base64,PHN2Zy8+",
            "data:image/png;base64,AAAA",
            "DATA:IMAGE/SVG+XML,%3Csvg%2F%3E",
            "data&colon;image/webp;base64,AAAA",
        ] {
            let html = format!(r#"{GOOD}<img alt="" src="{src}">"#);
            assert_eq!(
                fragment_problems("brand", &frag(&html), &["en"]),
                Vec::<String>::new(),
                "{src}"
            );
        }
        for bad in [
            r#"<img src="data:text/html,x">"#,
            r#"<img src="data:image/svg+xmlx,x">"#,
            r#"<img srcset="data:image/png;base64,AAAA 1x">"#,
            r#"<a href="data:image/svg+xml;base64,PHN2Zy8+">x</a>"#,
            r#"<iframe src="data:image/svg+xml;base64,PHN2Zy8+"></iframe>"#,
            r#"<video poster="data:image/png;base64,AAAA"></video>"#,
        ] {
            let html = format!("{GOOD}{bad}");
            let problems = fragment_problems("brand", &frag(&html), &["en"]);
            assert!(problems.iter().any(|p| p.contains("unsafe or external URL")), "{bad}");
        }
    }

    #[test]
    fn raw_text_cannot_hide_the_following_markup() {
        for name in ["textarea", "title", "style", "script", "xmp", "noembed", "noframes"] {
            let html = format!("<{name}><!-- <i></{name}x></{name} ><img onerror=x>-->");
            let tags = start_tags(&html);
            assert_eq!(tags.len(), 2, "{name}");
            assert_eq!(tags[1].name, "img");
            let problems = fragment_problems("brand", &frag(&html), &["en"]);
            assert!(problems.iter().any(|p| p.contains("onerror")));
        }
    }

    #[test]
    fn raw_text_end_tag_attribute_cannot_hide_following_markup() {
        for name in ["textarea", "title", "style", "script", "xmp", "noembed", "noframes"] {
            let html = format!(r#"<{name}></{name} x="<textarea>"><img onerror=x>"#);
            let tags = start_tags(&html);
            assert_eq!(tags.len(), 2, "{name}");
            assert_eq!(tags[1].name, "img");
            let problems = fragment_problems("brand", &frag(&html), &["en"]);
            assert!(problems.iter().any(|p| p.contains("onerror")), "{name}");
        }
    }

    #[test]
    fn manifest_rejects_unsafe_lang_attr() {
        for bad in ["lang", "data-", "data-Lang", "data-x]{}body{color:red}"] {
            let mut f = frag(GOOD);
            f.manifest.lang_attr = bad.to_owned();
            let problems = fragment_problems("brand", &f, &["en"]);
            assert!(problems.iter().any(|p| p.contains("lang_attr")), "{bad}");
        }
    }

    #[test]
    fn fragment_styles_and_links_cannot_inject_markup_or_script() {
        let mut f = frag(GOOD);
        f.style_css = "/* </STYLE> */".into();
        assert_ne!(fragment_problems("brand", &f, &["en"]).len(), 0);
        let html = GOOD.replace("#brand-colours", "java&#x73;cript:run()");
        assert_ne!(fragment_problems("brand", &frag(&html), &["en"]).len(), 0);
    }

    #[test]
    fn a_good_fragment_has_no_problems() {
        assert_eq!(fragment_problems("brand", &frag(GOOD), &["en"]), Vec::<String>::new());
    }

    #[test]
    fn weights_and_unicode_ranges_are_validated() {
        for (weight, css) in [("400", Some("400")), (r#""100 900""#, Some("100 900"))] {
            let w: FontWeight = serde_json::from_str(weight).unwrap();
            assert_eq!(w.css().as_deref(), css);
        }
        for weight in [r#""900 100""#, r#""400""#, r#""1 2 3""#, r#""a b""#, "0", "1001"] {
            let w: FontWeight = serde_json::from_str(weight).unwrap();
            assert_eq!(w.css(), None, "{weight}");
        }
        for ok in ["U+0000-00FF, U+0131", "u+4??", "U+26"] {
            assert!(is_unicode_range(ok), "{ok}");
        }
        for bad in [
            "",
            "0000-00FF",
            "U+00FF-0000",
            "U+110000",
            "U+?4",
            "U+1;}body{color:red",
            "U+26,",
        ] {
            assert!(!is_unicode_range(bad), "{bad}");
        }
    }

    #[test]
    fn a_script_fails() {
        let html = GOOD.replace("<h3>", "<SCRIPT>alert(1)</SCRIPT><h3>");
        let problems = fragment_problems("brand", &frag(&html), &["en"]);
        assert!(problems.iter().any(|p| p.contains("<script>")), "{problems:?}");
    }

    #[test]
    fn an_unprefixed_id_fails() {
        let html = GOOD.replace("<h3>", r#"<h3 id="colours">"#);
        let problems = fragment_problems("brand", &frag(&html), &["en"]);
        assert!(problems.iter().any(|p| p.contains(r#"id "colours""#)), "{problems:?}");
    }

    #[test]
    fn a_dangling_link_a_missing_section_and_other_languages_fail() {
        let html = GOOD
            .replace("#brand-colours", "#brand-nope")
            .replace("brand-colours\"", "brand-x\"");
        let problems = fragment_problems("brand", &frag(&html), &["en", "uk"]);
        assert!(problems.iter().any(|p| p.contains("#brand-nope")), "{problems:?}");
        assert!(
            problems.iter().any(|p| p.contains("section brand-colours is listed")),
            "{problems:?}"
        );
        assert!(problems.iter().any(|p| p.contains("languages")), "{problems:?}");
    }

    #[test]
    fn tags_parse_quoted_unquoted_and_comments() {
        let tags = start_tags(r#"<!-- <b id=x> --><p class="a b" id='y' hidden data-n=3>t</p>"#);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].attr("class"), Some("a b"));
        assert_eq!(tags[0].attr("id"), Some("y"));
        assert_eq!(tags[0].attr("hidden"), Some(""));
        assert_eq!(tags[0].attr("data-n"), Some("3"));
    }

    #[test]
    fn markup_after_a_comment_the_browser_has_closed_is_seen() {
        for html in [
            "<!-- x --!><img onerror=x>-->",
            "<!----!><img onerror=x>-->",
            "<!x <textarea><img onerror=x>",
            "<?x <textarea><img onerror=x>",
            "</ <textarea><img onerror=x>",
            r#"</p title="<textarea>"><img onerror=x>"#,
        ] {
            let tags = start_tags(html);
            assert_eq!(
                tags.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
                ["img"],
                "{html}"
            );
        }
        for html in ["<!---!><img>-->", "<!--!><img>-->", "<!--> <!---> <!x> </> <img>"] {
            let expected = usize::from(html.ends_with("<img>"));
            assert_eq!(start_tags(html).len(), expected, "{html}");
        }
    }

    #[test]
    fn markup_the_scanner_would_read_differently_than_a_browser_fails() {
        for hidden in [
            "<svg><style><img src=x onerror=x></style></svg>",
            "<math><style><img src=x onerror=x></style></math>",
            "<svg><title><img src=x onerror=x></title></svg>",
            "<svg></svg><svg><textarea><img src=x onerror=x></textarea></svg>",
            "<svg><![CDATA[><textarea>]]></svg><img src=x onerror=x>",
            "<noscript><!--</noscript><img src=x onerror=x>-->",
        ] {
            let html = GOOD.replace("<h3>", &format!("{hidden}<h3>"));
            assert_ne!(fragment_problems("brand", &frag(&html), &["en"]).len(), 0, "{hidden}");
        }
        for fine in [
            r#"<svg><title>a &lt; b</title><style>.x { fill: red }</style><path d="M0"/></svg>"#,
            r#"<style>a::after{content:"<"}</style>"#,
        ] {
            let html = GOOD.replace("<h3>", &format!("{fine}<h3>"));
            assert_eq!(
                fragment_problems("brand", &frag(&html), &["en"]),
                Vec::<String>::new(),
                "{fine}"
            );
        }
    }

    #[test]
    fn section_html_takes_nested_sections_whole() {
        let html = r#"<section id="a"><section id="b">B</section><p>x</p></section><section id="c">C</section>"#;
        assert_eq!(
            section_html(html, "a"),
            Some(r#"<section id="a"><section id="b">B</section><p>x</p></section>"#)
        );
        assert_eq!(section_html(html, "c"), Some(r#"<section id="c">C</section>"#));
        assert_eq!(section_html(html, "z"), None);
    }

    #[test]
    fn section_html_counts_only_real_section_tags() {
        for html in [
            r#"<section id="a"><section-card>X</section-card><p>Y</p></section>"#,
            r#"<section id="a"><section-head>H</section-head><section id="b">B</section><p>Y</p></section>"#,
            r#"<section id="a"><!-- </section> --><p>Y</p></section>"#,
        ] {
            assert_eq!(section_html(html, "a"), Some(html));
        }
        assert_eq!(section_html(r#"<section id="a"><p>x</p></section"#, "a"), None);
    }
}
