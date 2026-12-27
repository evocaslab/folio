//! URL policy shared by Markdown destinations and HTML attributes.

use std::borrow::Cow;

use html5ever::tendril::TendrilSink as _;
use html5ever::{ParseOpts, parse_document};
use markup5ever_rcdom::{NodeData, RcDom};

use crate::Tag;

/// Whether a decoded destination may be used in a link.
#[must_use]
pub fn allowed_link(value: &str) -> bool {
    classify(value) != Destination::Unsafe
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    Local,
    External,
    Unsafe,
}

fn classify(value: &str) -> Destination {
    // Browsers strip C0/space from the ends and drop tabs and newlines even inside a scheme.
    let normalized = value
        .trim_matches(|c: char| c <= ' ' || c.is_whitespace())
        .replace(['\r', '\n', '\t'], "")
        .to_ascii_lowercase();
    if normalized.starts_with("//") || normalized.contains('\\') {
        return Destination::Unsafe;
    }
    let first = normalized.split(['/', '?', '#']).next().unwrap_or_default();
    match first.split_once(':') {
        None => Destination::Local,
        Some(("http" | "https" | "mailto", _)) => Destination::External,
        Some(_) => Destination::Unsafe,
    }
}

/// Decode once in HTML attribute context, including named and semicolon-less references.
/// Preserve the original tag bytes for source locations and offline address checks.
fn decoded(value: &str) -> Cow<'_, str> {
    if !value.contains('&') {
        return Cow::Borrowed(value);
    }
    let html = format!(r#"<a href="{}">"#, value.replace('"', "&quot;"));
    let doc = parse_document(RcDom::default(), ParseOpts::default()).one(html);
    let mut stack = vec![std::rc::Rc::clone(&doc.document)];
    while let Some(node) = stack.pop() {
        if let NodeData::Element { attrs, .. } = &node.data
            && let Some(attr) = attrs.borrow().first()
        {
            return Cow::Owned(attr.value.to_string());
        }
        stack.extend(node.children.borrow().iter().cloned());
    }
    Cow::Borrowed(value)
}

fn destinations(name: &str, raw: &str) -> Destination {
    let value = decoded(raw);
    // Check every list entry. Width and density descriptors in srcset are harmless
    // local tokens, so a malformed descriptor cannot hide a later scheme.
    let mut result = Destination::Local;
    for url in value.split(|c: char| {
        (name == "srcset" && c == ',') || (matches!(name, "ping" | "srcset") && c.is_ascii_whitespace())
    }) {
        match classify(url) {
            Destination::Unsafe => return Destination::Unsafe,
            Destination::External => result = Destination::External,
            Destination::Local => {}
        }
    }
    result
}

/// Whether `raw` is an image held in the address itself. Behind `<img src>` it runs no script and fetches nothing,
/// and the page policy allows it (`img-src data:`).
fn embedded_image(raw: &str) -> bool {
    let value = decoded(raw).trim().to_ascii_lowercase();
    let Some(rest) = value.strip_prefix("data:image/") else {
        return false;
    };
    let kind = rest.split([';', ',']).next().unwrap_or_default();
    matches!(kind, "svg+xml" | "png" | "jpeg" | "gif" | "webp" | "avif")
}

/// External URLs are allowed only on ordinary links and the site's declared assets.
pub(crate) fn problem(tag: &Tag, site_asset: bool) -> Option<Destination> {
    let mut problem = None;
    for (name, value) in &tag.attrs {
        let name = name.as_str();
        if !matches!(
            name,
            "href" | "xlink:href" | "src" | "srcset" | "ping" | "action" | "formaction" | "poster"
        ) {
            continue;
        }
        if tag.name == "img" && name == "src" && embedded_image(value) {
            continue;
        }
        match destinations(name, value) {
            Destination::Unsafe => return Some(Destination::Unsafe),
            Destination::External => {
                let link = tag.name == "a" && name == "href";
                let asset = site_asset && matches!((tag.name.as_str(), name), ("link", "href") | ("script", "src"));
                if !link && !asset {
                    problem = Some(Destination::External);
                }
            }
            Destination::Local => {}
        }
    }
    problem
}
