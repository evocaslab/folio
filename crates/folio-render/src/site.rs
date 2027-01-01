//! Site mode: the parts that differ from the one-file page. The page's head and scripts load by `src` from the same
//! origin, the header gets a menu and the footer links, and the folder gets a `404.html`, a favicon, `llms.txt` and
//! `sitemap.xml`. See `docs/decisions/` for why the page keeps one template.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use folio_core::rules::BEACON_SCRIPT;
use folio_core::{Language, Site, SiteLink, Spec, Text};

use crate::html::{esc, one, slash, spans};
use crate::icons;
use crate::ui::Interface;

/// The site's own styles: the table alignment classes, the menu, the footer links and the 404 page.
pub(crate) const CSS: &str = include_str!("../assets/site.css");

/// Interface words the site parts need, in every language.
pub(crate) struct Words {
    pub menu: Text,
    pub footer_links: Text,
    pub breadcrumb: Text,
    pub share: Text,
    pub copied: Text,
    pub section_link: Text,
    pub analytics: Text,
}

impl Words {
    /// The built-in words in `langs`.
    pub(crate) fn new(ui: &Interface, langs: &[Language]) -> Self {
        let word = |key: &str| ui.text(key, None, langs);
        Self {
            menu: word("menu"),
            footer_links: word("footer-links"),
            analytics: word("analytics"),
            breadcrumb: word("breadcrumb"),
            share: word("share"),
            copied: word("copied"),
            section_link: word("section-link"),
        }
    }
}

/// The script a site adds to the page's own: the share button and the copy on a heading link.
pub(crate) const JS: &str = include_str!("../assets/site.js");

/// The breadcrumb before the title; empty without `site.home`.
pub(crate) fn crumb(site: &Site, name: &str, words: &Words, langs: &[Language]) -> String {
    let Some(home) = &site.home else {
        return String::new();
    };
    let mark = home.mark.as_deref().map_or_else(String::new, |src| {
        format!(r#"<img src="{}" alt="" width="24" height="24">"#, esc(src))
    });
    format!(
        "\n <nav class=\"crumb\" aria-label=\"{}\"><a href=\"{}\">{mark}<span>{}</span></a> <span aria-hidden=\"true\">\u{203a}</span> <span>{}</span></nav>",
        slash(&words.breadcrumb, langs),
        esc(&home.href),
        spans(&home.label, langs),
        esc(name),
    )
}

/// The share button of the header, hidden until the script shows it, and the line that says "Copied".
pub(crate) fn share(words: &Words, langs: &[Language]) -> String {
    format!(
        "\n  <button type=\"button\" class=\"tb solo\" id=\"shareBtn\" data-copied=\"{}\" aria-label=\"{label}\" title=\"{label}\" hidden>{}</button><span id=\"shareStatus\" role=\"status\"></span>",
        slash(&words.copied, langs),
        icons::svg("external"),
        label = slash(&words.share, langs),
    )
}

/// Point the panels' relative links at the sources online: a site holds only its own files, so `docs/usage.md`
/// would not be found there. In-page, root and absolute links stay as they are.
pub(crate) fn source_links(panes: &str, source: Option<&str>) -> String {
    const OPEN: &str = "<a href=\"";
    let Some(source) = source else {
        return panes.to_owned();
    };
    let source = esc(source);
    let mut parts = panes.split(OPEN);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str(OPEN);
        let target = part.split('"').next().unwrap_or_default();
        let scheme = target.split(['/', '?', '#']).next().unwrap_or_default();
        if target.is_empty() || target.starts_with(['#', '/']) || scheme.contains(':') {
            out.push_str(part);
        } else {
            out.push_str(&source);
            out.push_str(part.strip_prefix("./").unwrap_or(part));
        }
    }
    out
}

/// Give every `h2` and `h3` of the panels an address and a visible link to it. A section fold already has an id: its
/// link floats beside the summary, so it works while the fold is closed and no control sits inside another.
pub(crate) fn anchors(panes: &str, words: &Words, langs: &[Language]) -> String {
    let label = slash(&words.section_link, langs);
    let link = |id: &str| {
        format!(
            r##"<a class="anchor" href="#{id}" aria-label="{label}" title="{label}">{}</a>"##,
            icons::svg("link")
        )
    };
    let mut out = String::with_capacity(panes.len());
    let mut used = std::collections::BTreeSet::new();
    let mut rest = panes;
    while let Some(at) = rest.find('<') {
        let (before, tag) = rest.split_at(at);
        out.push_str(before);
        if let Some(id) = attr_after(tag, r#"<details class="fold" id=""#) {
            out.push_str(&link(id));
        } else if let Some(id) = attr_after(tag, r#"<section role="tabpanel" id=""#)
            && let Some((head, tail)) = tag.split_once("</h2>")
        {
            out.push_str(head);
            out.push_str(&link(id));
            out.push_str("</h2>");
            rest = tail;
            continue;
        } else if !out.ends_with("<summary>")
            && let Some((inner, tail)) = tag.strip_prefix("<h3>").and_then(|t| t.split_once("</h3>"))
        {
            let id = slug(inner, &mut used);
            let _ = write!(out, r#"<h3 id="{id}">{inner}{}</h3>"#, link(&id));
            rest = tail;
            continue;
        }
        out.push('<');
        rest = tag.get(1..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

/// The value that follows `open` at the start of `tag`, up to its closing quote.
fn attr_after<'a>(tag: &'a str, open: &str) -> Option<&'a str> {
    tag.strip_prefix(open)?.split_once('"').map(|(value, _)| value)
}

/// `h-the-words-of-a-heading` from its inner HTML, numbered when taken; the prefix keeps clear of the page's own ids.
fn slug(inner: &str, used: &mut std::collections::BTreeSet<String>) -> String {
    let mut words = String::new();
    let mut in_tag = false;
    for c in inner.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if in_tag => {}
            c if c.is_alphanumeric() => words.extend(c.to_lowercase()),
            _ if !words.ends_with('-') && !words.is_empty() => words.push('-'),
            _ => {}
        }
    }
    let base = format!("h-{}", words.trim_end_matches('-'));
    let mut id = base.clone();
    let mut n = 2;
    while !used.insert(id.clone()) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// `text-align` of a Markdown table cell as a class (the policy allows no `style=`).
pub(crate) fn align_classes(panes: &str) -> String {
    panes
        .replace(r#" style="text-align: left""#, r#" class="al-l""#)
        .replace(r#" style="text-align: center""#, r#" class="al-c""#)
        .replace(r#" style="text-align: right""#, r#" class="al-r""#)
}

/// The charts of a site stay the build's static drawing: the policy blocks the `style=` the chart script writes,
/// and without its data block the script leaves a chart alone.
pub(crate) fn static_charts(panes: &str) -> String {
    let mut parts = panes.split(r#"</details><script type="application/json">"#);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str("</details>");
        out.push_str(part.split_once("</script>").map_or(part, |(_, rest)| rest));
    }
    out
}

/// The `style=` values of the chart drawings in `panes`; their characters cannot leave a CSS string or rule.
pub(crate) fn chart_styles(panes: &str) -> BTreeSet<String> {
    panes
        .split(r#" style=""#)
        .skip(1)
        .filter_map(|rest| rest.split_once('"'))
        .map(|(value, _)| value)
        .filter(|value| {
            value
                .strip_prefix("fill:")
                .or_else(|| value.strip_prefix("stroke:"))
                .and_then(|v| v.strip_prefix("var(--ui-chart-"))
                .and_then(|v| v.strip_suffix(')'))
                .is_some_and(|v| v.chars().all(|c| c.is_ascii_alphanumeric() || ", #".contains(c)))
        })
        .map(str::to_owned)
        .collect()
}

/// The `style=` of folio's own drawings (`values`) as `data-sx=`, and the stylesheet rules that do what they did.
pub(crate) fn style_rules(panes: &str, values: &BTreeSet<String>) -> (String, String) {
    let mut panes = panes.replace(r#" style="""#, "");
    let mut css = String::new();
    for value in values {
        let style = format!(r#" style="{value}""#);
        if !panes.contains(&style) {
            continue;
        }
        panes = panes.replace(&style, &format!(r#" data-sx="{value}""#));
        // `style=` wins over the drawing's own stylesheet, so its rule has to as well
        let rule = value
            .split(';')
            .map(|d| format!("{} !important", d.trim_end_matches("!important").trim_end()))
            .collect::<Vec<_>>()
            .join(";");
        let _ = writeln!(css, r#"[data-sx="{value}"]{{{rule}}}"#);
    }
    (panes, css)
}

/// The text of one language, raw (for the plain-text files), falling back to the first language that has it.
fn plain<'a>(t: &'a Text, lang: &str) -> &'a str {
    t.get(lang).or_else(|| t.values().next()).map_or("", String::as_str)
}

/// The head parts after `<title>`: description, canonical address, Open Graph, icon and the stylesheet.
pub(crate) fn head(site: &Site, title: &str, lang: &str) -> String {
    let description = one(&site.description, lang);
    let url = esc(&site.url);
    format!(
        r#"<meta name="description" content="{description}">
<link rel="canonical" href="{url}">
<meta property="og:type" content="website">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{url}">
<link rel="icon" type="image/svg+xml" href="favicon.svg">
<link rel="stylesheet" href="site.css">"#
    )
}

/// The script file, then the analytics beacon when the spec turns it on.
pub(crate) fn body_scripts(site: &Site) -> String {
    let mut out = String::from(r#"<script src="site.js"></script>"#);
    if let Some(a) = &site.analytics {
        // the same snippet as the organisation's site build (evocaslab.github.io/build.py)
        let _ = write!(
            out,
            "\n<script type='module' src='{BEACON_SCRIPT}' data-cf-beacon='{{\"token\": \"{}\"}}'></script>",
            esc(&a.cloudflare_token)
        );
    }
    out
}

fn link(l: &SiteLink, langs: &[Language]) -> String {
    format!(
        r#"<a href="{}">{}<span>{}</span></a>"#,
        esc(&l.href),
        l.icon.as_deref().map_or_else(String::new, icons::svg),
        spans(&l.label, langs)
    )
}

/// The menu in the header; empty without entries.
pub(crate) fn nav(site: &Site, words: &Words, langs: &[Language]) -> String {
    if site.menu.is_empty() {
        return String::new();
    }
    let items: Vec<String> = site.menu.iter().map(|l| link(l, langs)).collect();
    format!(
        "\n <nav class=\"site-nav\" aria-label=\"{}\">{}</nav>",
        slash(&words.menu, langs),
        items.join("")
    )
}

/// The footer links and, when analytics is on, what is counted.
pub(crate) fn footer(site: &Site, words: &Words, langs: &[Language]) -> String {
    let mut out = String::new();
    if !site.footer.is_empty() {
        let items: Vec<String> = site.footer.iter().map(|l| link(l, langs)).collect();
        let _ = write!(
            out,
            "\n<nav class=\"site-links\" aria-label=\"{}\">{}</nav>",
            slash(&words.footer_links, langs),
            items.join("")
        );
    }
    if site.analytics.is_some() {
        let _ = write!(out, "\n<p class=\"analytics\">{}</p>", spans(&words.analytics, langs));
    }
    out
}

/// The path of the site's address (`/folio/` for `https://host/folio/`), for links that must stay on the origin.
fn path_of(url: &str) -> &str {
    url.strip_prefix("https://")
        .and_then(|rest| rest.find('/').and_then(|i| rest.get(i..)))
        .unwrap_or("/")
}

/// `404.html`: the page a host serves for an unknown address; it links back by absolute paths because it can be
/// served from any depth.
pub(crate) fn not_found(spec: &Spec, site: &Site, ui: &Interface, lang: &str) -> String {
    let langs = &spec.languages;
    let words = |key: &str| ui.text(key, None, langs);
    let csp = folio_core::rules::site_csp(site.analytics.is_some());
    let root = path_of(&site.url);
    let title = format!("{} · {}", plain(&words("not-found"), lang), plain(&spec.title, lang));
    format!(
        r#"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="{csp}">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<meta name="robots" content="noindex">
<title>{title}</title>
<link rel="icon" type="image/svg+xml" href="{root}favicon.svg">
<link rel="stylesheet" href="{root}site.css">
</head>
<body class="notfound">
<main id="main">
<h1>{heading}</h1>
<p><a href="{root}">{back}</a></p>
</main>
</body>
</html>
"#,
        lang = esc(lang),
        csp = csp,
        title = esc(&title),
        root = esc(root),
        heading = spans(&words("not-found"), langs),
        back = spans(&words("back-home"), langs),
    )
}

/// `favicon.svg`: the first letter of the name on the primary colour.
pub(crate) fn favicon(name: &str) -> String {
    let letter: String = name
        .chars()
        .next()
        .map_or_else(|| "F".to_owned(), |c| c.to_uppercase().collect());
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><rect width=\"32\" height=\"32\" rx=\"6\" fill=\"#1d4ed8\"/><text x=\"16\" y=\"23\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"700\" text-anchor=\"middle\" fill=\"#ffffff\">{}</text></svg>\n",
        esc(&letter)
    )
}

/// `llms.txt` (llmstxt.org): the name, the one-line description, the pages and the links.
pub(crate) fn llms(spec: &Spec, site: &Site, lang: &str) -> String {
    let mut out = format!("# {}\n\n> {}\n\n", spec.name, plain(&site.description, lang));
    if let Some(t) = &spec.tagline {
        let _ = write!(out, "{}\n\n", plain(t, lang));
    }
    out.push_str("## Pages\n\n");
    for tab in &spec.tabs {
        let _ = writeln!(out, "- [{}]({}#pan-{})", plain(&tab.label, lang), site.url, tab.id);
    }
    let external: Vec<&SiteLink> = site
        .menu
        .iter()
        .chain(&site.footer)
        .filter(|l| l.href.starts_with("https://"))
        .collect();
    if !external.is_empty() {
        out.push_str("\n## Links\n\n");
        for l in external {
            let _ = writeln!(out, "- [{}]({})", plain(&l.label, lang), l.href);
        }
    }
    out
}

/// `sitemap.xml`: the one page, no date (a date would make the bytes depend on the clock).
pub(crate) fn sitemap(site: &Site) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n<url><loc>{}</loc></url>\n</urlset>\n",
        esc(&site.url)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Words {
        let t = |s: &str| Text::from([("en".to_owned(), s.to_owned())]);
        Words {
            menu: t("Menu"),
            footer_links: t("Footer links"),
            analytics: t("A"),
            breadcrumb: t("Breadcrumb"),
            share: t("Share"),
            copied: t("Copied"),
            section_link: t("Link"),
        }
    }

    #[test]
    fn footer_links_nav_has_an_accessible_label() {
        let langs = [Language {
            code: "en".to_owned(),
            label: "EN".to_owned(),
            name: "English".to_owned(),
            status: folio_core::LangStatus::Required,
        }];
        let site = Site {
            url: "https://example.org/".to_owned(),
            description: Text::english("Desc"),
            home: None,
            source: None,
            menu: vec![],
            footer: vec![SiteLink {
                label: Text::english("Repo"),
                href: "https://example.org/repo".to_owned(),
                icon: None,
            }],
            analytics: None,
        };
        let out = footer(&site, &words(), &langs);
        assert!(
            out.contains(r#"<nav class="site-links" aria-label="Footer links">"#),
            "{out}"
        );
    }

    #[test]
    fn source_base_is_escaped_as_an_attribute() {
        let html = source_links(r#"<a href="doc">"#, Some("https://example.org/\"&/"));
        assert!(html.contains("&quot;&amp;/doc"));
    }

    #[test]
    fn only_a_relative_link_points_at_the_sources() {
        let panes = concat!(
            r##"<a href="docs/usage.md#check">u</a><a href="./WHY.md">w</a><a href="#pan-a">a</a>"##,
            r#"<a href="/x">x</a><a href="https://e.test/">e</a><a href="mailto:a@e.test">m</a>"#
        );
        let out = source_links(panes, Some("https://e.test/blob/main/"));
        assert!(
            out.contains(r#"href="https://e.test/blob/main/docs/usage.md#check""#),
            "{out}"
        );
        assert!(out.contains(r#"href="https://e.test/blob/main/WHY.md""#), "{out}");
        assert!(
            out.contains(r##"<a href="#pan-a">a</a><a href="/x">x</a><a href="https://e.test/">"##),
            "{out}"
        );
        assert!(out.contains(r#"href="mailto:a@e.test""#), "{out}");
        assert_eq!(source_links(panes, None), panes);
    }

    #[test]
    fn every_h2_and_h3_gets_a_link_and_a_fold_link_stays_outside_its_summary() {
        let panes = concat!(
            r#"<section role="tabpanel" id="pan-a" tabindex="0"><h2>A</h2>"#,
            r#"<details class="fold" id="sec-1-en" open><summary><h3>One</h3></summary>"#,
            r#"<h3>Two words</h3></details><h3>Two words</h3></section>"#
        );
        let out = anchors(panes, &words(), &[]);
        assert!(out.contains(r##"href="#pan-a""##), "{out}");
        assert!(out.contains(r#"</a><details class="fold" id="sec-1-en""#), "{out}");
        assert!(out.contains("<summary><h3>One</h3></summary>"), "{out}");
        assert!(out.contains(r#"<h3 id="h-two-words">"#), "{out}");
        assert!(out.contains(r#"<h3 id="h-two-words-2">"#), "{out}");
    }
}
