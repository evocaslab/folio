//! The page rules of `folio check`, on top of the spec contract ([`crate::validate`]): ids unique, in-page links
//! resolve, no network reference outside a link, the size budget, and the repo's deny list.
//!
//! Pure: the caller reads the files and renders the page; these functions only look at strings. The HTML is scanned
//! with [`start_tags`], which is enough for folio's own output; the text inside `<script>` and `<style>` is not markup
//! and is skipped for ids and links (it is still searched for network references).
//!
//! fancy-regex 0.20: `Regex::new` fails on a bad pattern, and `is_match` returns a `Result` too (a run-time error such
//! as the backtrack limit), so both become findings instead of a panic.

use serde_json::Value;

use crate::check::{CONTRACT, Finding};
use crate::fragment::{Tag, start_tags, value_starts};
use crate::items;
use crate::model::{DEFAULT_MAX_BYTES, Spec};
use crate::urls::{Destination, problem};

/// Two elements of the page share an id.
pub const ID_DUPLICATE: &str = "id-duplicate";
/// An in-page link (`href="#x"`) names no id of the page.
pub const LINK_UNRESOLVED: &str = "link-unresolved";
/// An unsafe URL or a network address outside the `href` of a link.
pub const NETWORK_REF: &str = "network-ref";
/// The page is larger than its budget (`check.max_bytes`).
pub const SIZE_BUDGET: &str = "size-budget";
/// A source text matches a pattern of `check.deny_patterns`.
pub const DENY_PATTERN: &str = "deny-pattern";
/// The committed page differs from what its sources build.
pub const OUTPUT_STALE: &str = "output-stale";
/// The fixed overview tabs are out of order or behind another tab, or there is a Files tab (a warning).
pub const TAB_ORDER: &str = "tab-order";

/// The tabs every overview shares, in their order. A page may leave one out.
const FIXED_TABS: [&str; 4] = ["overview", "brand", "decisions", "questions"];

/// Warnings about the tabs: the fixed ones that are present come first and in order, and no tab lists files.
#[must_use]
pub fn tab_findings(spec: &Spec) -> Vec<Finding> {
    let ids: Vec<&str> = spec.tabs.iter().map(|t| t.id.as_str()).collect();
    let fixed: Vec<&str> = FIXED_TABS.into_iter().filter(|f| ids.contains(f)).collect();
    let mut out = Vec::new();
    if !ids.starts_with(&fixed) {
        out.push(Finding::warning(
            TAB_ORDER,
            "tabs",
            format!("put these tabs first, in this order: {}", fixed.join(", ")),
        ));
    }
    if ids.contains(&"files") {
        out.push(Finding::warning(
            TAB_ORDER,
            "tabs (id files)",
            "an overview has no Files tab: the repository already lists its files",
        ));
    }
    out
}

/// The page folder could not be loaded or rendered (a missing or malformed file, a stale fragment).
pub const LOAD: &str = "load";

/// A site page has a `<style>` element or a `style=` attribute.
pub const SITE_INLINE_STYLE: &str = "site-inline-style";
/// A site page has an inline `<script>`, an event handler attribute or a `javascript:` link.
pub const SITE_INLINE_SCRIPT: &str = "site-inline-script";
/// A site page loads a resource from another origin, or from a host the spec does not allow.
pub const SITE_EXTERNAL: &str = "site-external";
/// A site page's policy is missing, allows inline code, or names a host the spec does not allow.
pub const SITE_CSP: &str = "site-csp";
/// A file of the site folder is missing.
pub const SITE_FILE: &str = "site-file";

/// The files `folio build --site` writes.
pub const SITE_FILES: [&str; 7] = [
    "index.html",
    "404.html",
    "site.css",
    "site.js",
    "favicon.svg",
    "llms.txt",
    "sitemap.xml",
];
/// The host that serves the Cloudflare Web Analytics beacon.
pub const BEACON_HOST: &str = "https://static.cloudflareinsights.com";
/// The host that takes the beacon's page view report.
pub const REPORT_HOST: &str = "https://cloudflareinsights.com";
/// The beacon script's address.
pub const BEACON_SCRIPT: &str = "https://static.cloudflareinsights.com/beacon.min.js";

/// Every rule code `folio check` can print, in the order of the table in `docs/usage.md`.
pub const CODES: [&str; 26] = [
    LOAD,
    CONTRACT,
    crate::i18n::I18N_STALE,
    crate::i18n::I18N_ORPHAN,
    ID_DUPLICATE,
    LINK_UNRESOLVED,
    NETWORK_REF,
    SIZE_BUDGET,
    DENY_PATTERN,
    crate::theme_check::THEME_TOKEN,
    crate::theme_check::THEME_CONTRAST,
    items::ITEM_ID_FORM,
    items::ITEM_ID_DUPLICATE,
    items::ITEM_REF_UNRESOLVED,
    items::QUESTION_ANSWER,
    items::TEXT_REF_UNRESOLVED,
    crate::glossary::GLOSSARY_ENTRY,
    crate::glossary::GLOSSARY_UNKNOWN,
    crate::glossary::GLOSSARY_UNUSED,
    SITE_INLINE_STYLE,
    SITE_INLINE_SCRIPT,
    SITE_EXTERNAL,
    SITE_CSP,
    SITE_FILE,
    OUTPUT_STALE,
    TAB_ORDER,
];

/// The content security policy of a site page: files of its own origin only, plus the two analytics hosts when the
/// spec turns the beacon on. The renderer writes exactly this string and [`site_findings`] requires exactly it.
#[must_use]
pub fn site_csp(analytics: bool) -> String {
    let (script, connect) = if analytics {
        (format!(" {BEACON_HOST}"), format!(" connect-src {REPORT_HOST};"))
    } else {
        (String::new(), String::new())
    };
    format!(
        "default-src 'none'; style-src 'self'; script-src 'self'{script}; img-src 'self' data:; font-src 'self' data:;{connect} base-uri 'none'; form-action 'none'"
    )
}

/// The rules of a site folder over its files, `(name, text)` as read from disk: the seven files exist; the HTML pages
/// carry no `<style>`, `style=`, inline `<script>`, event handler or `javascript:` link; the policy is exactly
/// [`site_csp`]; and nothing loads from another origin except the canonical link and, when `site.analytics` is set,
/// the beacon. Page rules ([`page_findings`]) are separate.
#[must_use]
pub fn site_findings(spec: &Spec, files: &[(String, String)]) -> Vec<Finding> {
    let mut out = Vec::new();
    let analytics = spec.site.as_ref().is_some_and(|s| s.analytics.is_some());
    for name in SITE_FILES {
        if !files.iter().any(|(n, _)| n == name) {
            out.push(Finding::new(SITE_FILE, name, "the site folder has no such file"));
        }
    }
    for (file, html) in files.iter().filter(|(n, _)| n.rsplit('.').next() == Some("html")) {
        let mut csp_seen = false;
        for tag in start_tags(html) {
            let here = at(file, html, tag.start);
            if tag.name == "style" || tag.attr("style").is_some() {
                out.push(Finding::new(
                    SITE_INLINE_STYLE,
                    &here,
                    "inline style: the policy allows only the stylesheet file; use a class",
                ));
            }
            let handler = tag.attrs.iter().any(|(n, _)| n.starts_with("on"));
            let canonical = tag.name == "link" && tag.attr("rel") == Some("canonical");
            let beacon = analytics && tag.name == "script" && tag.attr("src") == Some(BEACON_SCRIPT);
            let url = problem(&tag, canonical || beacon);
            let js_link = url == Some(Destination::Unsafe);
            if (tag.name == "script" && tag.attr("src").is_none()) || handler || js_link {
                out.push(Finding::new(
                    SITE_INLINE_SCRIPT,
                    &here,
                    "inline script: the policy allows only the script file",
                ));
            }
            if tag.name == "meta"
                && tag
                    .attr("http-equiv")
                    .is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy"))
            {
                csp_seen = true;
                let content = tag.attr("content").unwrap_or_default();
                if content != site_csp(analytics) {
                    out.push(Finding::new(
                        SITE_CSP,
                        &here,
                        format!("policy is {content:?}, expected {:?}", site_csp(analytics)),
                    ));
                }
            }
            if url == Some(Destination::External) {
                out.push(Finding::new(
                    SITE_EXTERNAL,
                    &here,
                    "the page may load only its own files",
                ));
            }
        }
        if !csp_seen {
            out.push(Finding::new(
                SITE_CSP,
                file,
                "the page has no content security policy meta tag",
            ));
        }
    }
    for (file, text) in files {
        asset_refs(file, text, &mut out);
    }
    out
}

/// Addresses of another origin in the stylesheet (`url()` and `@import`, comments apart) and in the script (quoted
/// `http(s)://` strings; the SVG namespace is a name, not an address). The policy would block both in the browser.
fn asset_refs(file: &str, text: &str, out: &mut Vec<Finding>) {
    let extension = file.rsplit('.').next();
    let (text, openers): (String, &[&str]) = match extension {
        Some("css") => (without_css_comments(text), &["url(", "@import"]),
        Some("js") => (text.to_owned(), &["\"", "'", "`"]),
        _ => return,
    };
    let lower = text.to_ascii_lowercase();
    for opener in openers {
        for (at_opener, _) in lower.match_indices(opener) {
            let mut rest = lower.get(at_opener + opener.len()..).unwrap_or_default();
            if extension == Some("css") {
                rest = rest.trim_start().trim_start_matches(['"', '\'']);
            }
            let p = lower.len() - rest.len();
            let remote = rest.starts_with("http://")
                || rest.starts_with("https://")
                || (extension == Some("css") && rest.starts_with("//"));
            if remote && !is_svg_namespace(&text, p) {
                out.push(Finding::new(
                    SITE_EXTERNAL,
                    at(file, &text, p),
                    "another origin: the page may load only its own files",
                ));
            }
        }
    }
}

/// `css` with every comment blanked, line breaks kept, so that offsets and line numbers stay.
fn without_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some((before, after)) = rest.split_once("/*") {
        out.push_str(before);
        let (comment, tail) = after.split_once("*/").unwrap_or((after, ""));
        out.extend(comment.chars().filter(|c| *c == '\n'));
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// The rules over a rendered page: ids, links, network references and size. `file` names the page in the findings.
#[must_use]
pub fn page_findings(file: &str, html: &str, spec: &Spec) -> Vec<Finding> {
    let mut out = Vec::new();
    let tags = start_tags(html);
    let mut ids = std::collections::BTreeMap::new();
    for tag in &tags {
        if let Some(id) = tag.attr("id")
            && let Some(first) = ids.insert(id, tag.start)
        {
            ids.insert(id, first);
            out.push(Finding::new(
                ID_DUPLICATE,
                at(file, html, tag.start),
                format!("id {id:?} is used again (first at line {})", line(html, first)),
            ));
        }
    }
    for tag in &tags {
        for (name, value) in &tag.attrs {
            if name != "href" && name != "xlink:href" {
                continue;
            }
            if let Some(target) = value.strip_prefix('#')
                && !target.is_empty()
                && !ids.contains_key(target)
            {
                out.push(Finding::new(
                    LINK_UNRESOLVED,
                    at(file, html, tag.start),
                    format!("link to #{target}, which no element of the page has as its id"),
                ));
            }
        }
    }
    network_refs(file, html, &tags, spec.site.is_some(), &mut out);
    let max = spec.check.max_bytes.unwrap_or(DEFAULT_MAX_BYTES);
    let size = u64::try_from(html.len()).unwrap_or(u64::MAX);
    if size > max {
        out.push(Finding::new(
            SIZE_BUDGET,
            file,
            format!("page is {size} bytes, budget {max} (check.max_bytes)"),
        ));
    }
    out
}

/// The SVG namespace name as a script writes it: in markup it builds, or as the argument of `createElementNS`.
const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg\"";
const NAMESPACE_USES: [&str; 2] = ["xmlns=\"", "createElementNS(\""];

/// Whether the address at `p` is the SVG namespace name in one of those two places (nothing is fetched).
fn is_svg_namespace(html: &str, p: usize) -> bool {
    html.get(p..).is_some_and(|s| s.starts_with(SVG_NAMESPACE))
        && html
            .get(..p)
            .is_some_and(|s| NAMESPACE_USES.iter().any(|u| s.ends_with(u)))
}

/// `http(s)://` anywhere but at the start of a link's `href` value or an `xmlns` value (a namespace name, not
/// fetched), also the SVG namespace name inside a script (the chart script draws SVG).
fn network_refs(file: &str, html: &str, tags: &[Tag], site: bool, out: &mut Vec<Finding>) {
    let lower = html.to_ascii_lowercase();
    let code_spans = code_spans(&lower, tags);
    let mut rejected = std::collections::BTreeSet::new();
    for tag in tags {
        if problem(tag, site && site_address_tag(tag)).is_some() {
            rejected.insert(tag.start);
            out.push(Finding::new(
                NETWORK_REF,
                at(file, html, tag.start),
                format!("unsafe URL or external resource on <{}>", tag.name),
            ));
        }
    }
    let mut from = 0;
    while let Some(off) = lower.get(from..).and_then(|s| s.find("http")) {
        let p = from + off;
        from = p + 4;
        let rest = lower.get(p..).unwrap_or_default();
        if !(rest.starts_with("http://") || rest.starts_with("https://")) {
            continue;
        }
        let index = tags.partition_point(|tag| tag.end <= p);
        let tag = tags.get(index).filter(|tag| tag.start <= p);
        if is_svg_namespace(html, p) || (tag.is_none() && code_spans.iter().any(|r| r.contains(&p))) {
            continue;
        }
        let allowed = tag.is_some_and(|t| {
            rejected.contains(&t.start)
                || (site && site_address_tag(t))
                || t.attrs
                    .iter()
                    .zip(value_starts(html, t.start))
                    .any(|((name, _), start)| {
                        let link = name == "href" && t.name == "a";
                        let ns = name == "xmlns" || name.starts_with("xmlns:");
                        (link || ns) && start == p
                    })
        });
        if !allowed {
            let shown: String = html.get(p..).unwrap_or_default().chars().take(60).collect();
            let shown = shown
                .split(|c: char| c.is_whitespace() || c == '"' || c == '<')
                .next()
                .unwrap_or_default();
            out.push(Finding::new(
                NETWORK_REF,
                at(file, html, p),
                format!("network address {shown:?} outside a link href: the page must work offline"),
            ));
        }
    }
}

/// The tags of a site page that name an address without fetching it from the page's own rules: the canonical link,
/// the Open Graph and policy meta tags and the analytics beacon. [`site_findings`] checks each one exactly.
fn site_address_tag(t: &Tag) -> bool {
    let has = |name: &str, value: &str| t.attr(name).is_some_and(|v| v.eq_ignore_ascii_case(value));
    match t.name.as_str() {
        "link" => has("rel", "canonical"),
        "meta" => {
            has("http-equiv", "content-security-policy") || t.attr("property").is_some_and(|p| p.starts_with("og:"))
        }
        "script" => t.attr("src") == Some(BEACON_SCRIPT),
        _ => false,
    }
}

/// Byte ranges of `<code>...</code>` text (also `<pre><code>`): a URL written there is example text, never fetched.
/// Only a `<code>` element counts, and the text of a `<style>` or `<script>` inside it is cut out: the browser runs it.
/// `lower` is the page in ASCII lower case.
fn code_spans(lower: &str, tags: &[Tag]) -> Vec<std::ops::Range<usize>> {
    let upto = |from: usize, close: &str| lower.get(from..).and_then(|s| s.find(close)).map(|n| from + n);
    let mut out: Vec<std::ops::Range<usize>> = tags
        .iter()
        .filter(|t| t.name == "code")
        .filter_map(|t| Some(t.end..upto(t.end, "</code>")?))
        .collect();
    for tag in tags.iter().filter(|t| t.name == "style" || t.name == "script") {
        let end = upto(tag.end, &format!("</{}", tag.name)).unwrap_or(lower.len());
        out = out
            .into_iter()
            .flat_map(|r| [r.start..r.end.min(tag.end), r.start.max(end)..r.end])
            .filter(|r| !r.is_empty())
            .collect();
    }
    out
}

/// The repo's deny list over the spec's texts (every string except the `check` settings) and the Markdown sources.
/// `sources` are `(file name, text)`; their findings carry `file:line`, the spec's a dotted path.
#[must_use]
pub fn deny_findings(spec: &Spec, sources: &[(String, String)]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut patterns = Vec::new();
    for (i, d) in spec.check.deny_patterns.iter().enumerate() {
        match fancy_regex::Regex::new(&d.pattern) {
            Ok(re) => patterns.push((re, d)),
            Err(e) => out.push(Finding::new(
                CONTRACT,
                format!("check.deny_patterns[{i}]"),
                format!("pattern {:?} does not compile: {e}", d.pattern),
            )),
        }
    }
    if patterns.is_empty() {
        return out;
    }
    let mut texts = Vec::new();
    if let Ok(Value::Object(mut map)) = serde_json::to_value(spec) {
        map.remove("check");
        for (k, v) in map {
            strings(&v, &k, &mut texts);
        }
    }
    for (path, text) in texts {
        for line in text.lines() {
            matches(&patterns, line, &path, &mut out);
        }
    }
    for (file, text) in sources {
        for (n, line) in text.lines().enumerate() {
            matches(&patterns, line, &format!("{file}:{}", n + 1), &mut out);
        }
    }
    out
}

fn matches(
    patterns: &[(fancy_regex::Regex, &crate::model::DenyPattern)],
    line: &str,
    at: &str,
    out: &mut Vec<Finding>,
) {
    for (re, d) in patterns {
        match re.is_match(line) {
            Ok(false) => {}
            Ok(true) => out.push(Finding::new(
                DENY_PATTERN,
                at,
                format!("matches {:?}: {}", d.pattern, d.why),
            )),
            Err(e) => out.push(Finding::new(
                DENY_PATTERN,
                at,
                format!("pattern {:?} failed on this line: {e}", d.pattern),
            )),
        }
    }
}

/// Every string in `v` with its dotted path.
fn strings(v: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match v {
        Value::String(s) => out.push((path.to_owned(), s.clone())),
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                strings(item, &format!("{path}[{i}]"), out);
            }
        }
        Value::Object(map) => {
            for (k, item) in map {
                strings(item, &format!("{path}.{k}"), out);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// `file:line` of byte offset `p`.
fn at(file: &str, html: &str, p: usize) -> String {
    format!("{file}:{}", line(html, p))
}

/// 1-based line of byte offset `p`.
fn line(html: &str, p: usize) -> usize {
    html.get(..p).map_or(0, |s| s.matches('\n').count()) + 1
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;
    use crate::model::{CheckConfig, DenyPattern};

    fn spec(check: CheckConfig) -> Spec {
        let yaml = serde_json::json!({
            "schema": 1, "name": "T", "wordmark": {"lead": "T", "tail": "t"},
            "languages": [{"code": "en", "label": "En", "name": "English"}],
            "title": {"en": "Title with проект"}, "tagline": {"en": "Tag"},
            "sources": {"en": "OVERVIEW.md"}, "theme": "tokens.css",
            "ui": {"footer": {"en": "F"}, "command": "folio build", "version": {"en": "V"}},
            "tabs": []
        });
        let mut s: Spec = serde_json::from_value(yaml).unwrap();
        s.check = check;
        s
    }

    fn codes(f: &[Finding]) -> Vec<&str> {
        f.iter().map(|f| f.code).collect()
    }

    #[test]
    fn the_fixed_tabs_come_first_and_there_is_no_files_tab() {
        let tabs = |ids: &[&str]| {
            let mut s = spec(CheckConfig::default());
            s.tabs = ids
                .iter()
                .map(|id| {
                    let tab = serde_json::json!({"id": id, "icon": "info", "label": {"en": id}, "blocks": []});
                    serde_json::from_value(tab).unwrap()
                })
                .collect();
            tab_findings(&s)
        };
        assert_eq!(
            codes(&tabs(&["overview", "decisions", "questions", "vocabulary"])),
            [""; 0]
        );
        assert_eq!(codes(&tabs(&["bench", "kinds"])), [""; 0]);
        assert_eq!(codes(&tabs(&["decisions", "overview"])), [TAB_ORDER]);
        assert_eq!(codes(&tabs(&["overview", "notes", "questions"])), [TAB_ORDER]);
        assert_eq!(codes(&tabs(&["overview", "files"])), [TAB_ORDER]);
        assert!(tabs(&["files"]).iter().all(|f| f.warning));
    }

    const GOOD: &str = "<!doctype html>\n<main id=\"main\"><a href=\"#main\">top</a>\n\
        <a href=\"https://example.org/x\">site</a><svg xmlns=\"http://www.w3.org/2000/svg\"></svg>\n\
        <script>if (a<b) { x.id = 'main'; }</script></main>";

    #[test]
    fn a_remote_address_in_the_stylesheet_or_script_is_found() {
        for (file, text, found) in [
            ("site.css", "a{}\n@import url(https://fonts.example/x.css);", true),
            ("site.css", "a{background:url( '//cdn.example/x.png')}", true),
            ("site.css", "@import \"http://cdn.example/x.css\";", true),
            (
                "site.css",
                "/* https://example.org url(https://x) */\na{b:url(data:x)}",
                false,
            ),
            ("site.js", "fetch('https://example.org/x')", true),
            (
                "site.js",
                "// see https://example.org\ne.createElementNS(\"http://www.w3.org/2000/svg\")",
                false,
            ),
        ] {
            let mut out = Vec::new();
            asset_refs(file, text, &mut out);
            assert_eq!(!out.is_empty(), found, "{file}: {text}");
            assert!(out.iter().all(|f| f.code == SITE_EXTERNAL));
        }
    }

    #[test]
    fn url_attributes_are_checked_after_html_decoding_even_in_code() {
        let spec = spec(CheckConfig::default());
        for attr in [
            "href",
            "xlink:href",
            "src",
            "srcset",
            "ping",
            "action",
            "formaction",
            "poster",
        ] {
            let html = format!("<code><a {attr}=' JaVa&Tab;Scr&#105;pt&colon;run()'>x</a></code>");
            assert!(
                codes(&page_findings("p", &html, &spec)).contains(&NETWORK_REF),
                "{attr}"
            );
            let files = [("index.html".to_owned(), html)];
            assert!(codes(&site_findings(&spec, &files)).contains(&SITE_INLINE_SCRIPT));
        }
        for html in [
            "<code><img src='https://example.org/x'></code>",
            "<img src='https&colon;//example.org/x'>",
            "<img srcset='one 1x, javascript:x 2x'>",
            "<a ping='here //example.org'>",
            "<a href='data:text/html,abc'>",
        ] {
            assert!(codes(&page_findings("p", html, &spec)).contains(&NETWORK_REF), "{html}");
        }
        for url in [
            "mailto:a@b",
            "https://example.org/",
            "http://example.org/",
            "../a?b:c",
            "#",
        ] {
            assert_eq!(page_findings("p", &format!("<a href='{url}'>"), &spec).len(), 0);
        }
    }

    #[test]
    fn a_clean_page_has_no_findings() {
        assert_eq!(page_findings("p.html", GOOD, &spec(CheckConfig::default())), vec![]);
    }

    #[test]
    fn a_repeated_id_is_found_with_its_line() {
        let html = "<p id=\"a\">x</p>\n<p id=\"a\">y</p>";
        let f = page_findings("p.html", html, &spec(CheckConfig::default()));
        assert_eq!(codes(&f), [ID_DUPLICATE]);
        assert_eq!(f[0].path, "p.html:2");
    }

    #[test]
    fn a_link_to_a_missing_id_is_found() {
        let html = "<p id=\"a\"><a href=\"#a\">ok</a><a href=\"#b\">bad</a></p>";
        let f = page_findings("p.html", html, &spec(CheckConfig::default()));
        assert_eq!(codes(&f), [LINK_UNRESOLVED]);
        assert!(f[0].message.contains("#b"));
    }

    #[test]
    fn a_network_address_outside_a_link_href_is_found() {
        for html in [
            "<p>see https://example.org</p>",
            "<img src=\"http://example.org/a.png\">",
            "<a href=\"#x\" id=\"x\">https://example.org</a>",
            "<style>body{background:url(https://example.org/a.png)}</style>",
        ] {
            let f = page_findings("p.html", html, &spec(CheckConfig::default()));
            assert_eq!(codes(&f), [NETWORK_REF], "{html}");
        }
    }

    #[test]
    fn a_link_href_or_a_code_word_does_not_excuse_another_address() {
        for html in [
            // the style value starts like the href, but it is another attribute
            "<a style=\"background:url(https://example.org/t.png)\" href=\"https://example.org/t.png\">x</a>",
            "<a href=\"https://example.org\" title=\"https://example.org/more\">x</a>",
            // `<code>` in a stylesheet or script is not an element
            "<style>/* <code> */ a{background:url(https://example.org/a.png)} /* </code> */</style>",
            "<script>/* <code> */ fetch(\"https://example.org\") /* </code> */</script>",
            "<code><style>a{background:url(https://example.org/a.png)}</style></code>",
        ] {
            let f = page_findings("p.html", html, &spec(CheckConfig::default()));
            assert_eq!(codes(&f), [NETWORK_REF], "{html}");
        }
    }

    #[test]
    fn only_the_svg_namespace_name_is_allowed_in_a_script() {
        let ok = "<script>a(`<svg xmlns=\"http://www.w3.org/2000/svg\">`);\
            d.createElementNS(\"http://www.w3.org/2000/svg\", \"svg\")</script>";
        let found = page_findings("p.html", ok, &spec(CheckConfig::default()));
        assert_eq!(codes(&found), Vec::<&str>::new());
        for html in [
            "<script>fetch(\"http://www.w3.org/2000/svg\")</script>",
            "<script>d.createElementNS(\"http://example.org/svg\", \"a\")</script>",
            "<script>d.createElementNS(\"http://www.w3.org/2000/svg/x\", \"a\")</script>",
            "<img src=\"http://www.w3.org/2000/svg\">",
        ] {
            let f = page_findings("p.html", html, &spec(CheckConfig::default()));
            assert_eq!(codes(&f), [NETWORK_REF], "{html}");
        }
    }

    #[test]
    fn a_url_in_code_is_example_text() {
        for html in [
            "<p>use <code>https://example.org/x</code> here</p>",
            "<pre><code class=\"language-sh\">curl https://example.org</code></pre>",
        ] {
            let f = page_findings("p.html", html, &spec(CheckConfig::default()));
            assert!(f.iter().all(|f| f.code != NETWORK_REF), "{html}");
        }
        let f = page_findings(
            "p.html",
            "<p><code>a</code> https://example.org</p>",
            &spec(CheckConfig::default()),
        );
        assert!(
            f.iter().any(|f| f.code == NETWORK_REF),
            "text after code is still found"
        );
    }

    #[test]
    fn a_page_over_its_budget_is_found() {
        let small = CheckConfig {
            max_bytes: Some(10),
            ..CheckConfig::default()
        };
        let f = page_findings("p.html", GOOD, &spec(small));
        assert_eq!(codes(&f), [SIZE_BUDGET]);
        let enough = CheckConfig {
            max_bytes: Some(10_000),
            ..CheckConfig::default()
        };
        assert_eq!(page_findings("p.html", GOOD, &spec(enough)), vec![]);
    }

    fn deny(pattern: &str) -> CheckConfig {
        CheckConfig {
            deny_patterns: vec![DenyPattern {
                pattern: pattern.to_owned(),
                why: "spelling: проєкт".to_owned(),
            }],
            max_bytes: None,
        }
    }

    #[test]
    fn a_denied_pattern_is_found_in_the_spec_and_the_sources() {
        let src = vec![("OVERVIEW.md".to_owned(), "# T\n\nNo match.\nА проект тут.\n".to_owned())];
        let f = deny_findings(&spec(deny("[Пп]роект(?!ув)")), &src);
        let paths: Vec<&str> = f.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(codes(&f), [DENY_PATTERN, DENY_PATTERN]);
        // an English-only text is written as the plain string, so its path has no language key
        assert_eq!(paths, ["title", "OVERVIEW.md:4"]);
    }

    #[test]
    fn a_pattern_that_does_not_match_finds_nothing() {
        let src = vec![("OVERVIEW.md".to_owned(), "проектувати\n".to_owned())];
        assert_eq!(deny_findings(&spec(deny("[Пп]роект(?!ув)x")), &src), vec![]);
    }

    #[test]
    fn a_bad_pattern_is_a_contract_finding() {
        let f = deny_findings(&spec(deny("(")), &[]);
        assert_eq!(codes(&f), [CONTRACT]);
        assert_eq!(f[0].path, "check.deny_patterns[0]");
    }
}
