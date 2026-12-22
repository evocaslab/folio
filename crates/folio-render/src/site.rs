//! Site mode: the parts that differ from the one-file page. The page's head and scripts load by `src` from the same
//! origin, the header gets a menu and the footer links, and the folder gets a `404.html`, a favicon, `llms.txt` and
//! `sitemap.xml`. See `docs/decisions/` for why the page keeps one template.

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
    pub analytics: Text,
}

/// `text-align` of a Markdown table cell as a class (the policy allows no `style=`).
pub(crate) fn align_classes(panes: &str) -> String {
    panes
        .replace(r#" style="text-align: left""#, r#" class="al-l""#)
        .replace(r#" style="text-align: center""#, r#" class="al-c""#)
        .replace(r#" style="text-align: right""#, r#" class="al-r""#)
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
        let _ = write!(out, "\n<nav class=\"site-links\">{}</nav>", items.join(""));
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
