//! Included fragments: the `include` block (one table of contents, then the chosen sections) and the page-level CSS
//! the fragments bring (their tokens, and each font file once, by hash).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use folio_core::{Block, FontRef, Fragment, Include, Input, section_html};

use crate::RenderError;
use crate::html::{esc, slash, spans};

/// The included section ids of `inc`, in order: the named ones, else every section of the manifest.
fn chosen<'a>(input: &'a Input, inc: &'a Include) -> Result<(&'a Fragment, Vec<&'a str>), RenderError> {
    let frag = input
        .fragments
        .get(&inc.id)
        .ok_or_else(|| RenderError::MissingFragment(inc.id.clone()))?;
    let ids = inc.sections.as_ref().map_or_else(
        || frag.manifest.sections.iter().map(|s| s.id.as_str()).collect(),
        |list| list.iter().map(String::as_str).collect(),
    );
    Ok((frag, ids))
}

/// One table of contents for every `include` in a tab's blocks, in order; empty when the tab includes nothing.
pub(crate) fn toc(input: &Input, blocks: &[Block]) -> Result<String, RenderError> {
    let langs = &input.spec.languages;
    let mut items = String::new();
    for inc in includes(blocks) {
        let (frag, ids) = chosen(input, inc)?;
        for id in ids {
            let section = frag.manifest.sections.iter().find(|s| s.id == id).ok_or_else(|| {
                RenderError::MissingFragmentSection {
                    id: inc.id.clone(),
                    section: id.to_owned(),
                }
            })?;
            let _ = write!(
                items,
                r##"<li><a href="#{}">{}</a></li>"##,
                esc(&section.id),
                spans(&section.title, langs)
            );
        }
    }
    if items.is_empty() {
        return Ok(String::new());
    }
    let ui = crate::ui::Interface::builtin()?;
    let label = ui.text("contents", None, langs);
    Ok(format!(
        r#"<nav class="toc" aria-label="{}"><ol>{items}</ol></nav>"#,
        slash(&label, langs)
    ))
}

/// The `include` blocks of a tab, also inside level blocks.
fn includes(blocks: &[Block]) -> Vec<&Include> {
    let mut out = Vec::new();
    for b in blocks {
        match b {
            Block::Include(inc) => out.push(inc),
            _ => out.extend(includes(b.children().unwrap_or_default())),
        }
    }
    out
}

/// The HTML of one `include` block: the whole fragment, or its named sections in order.
pub(crate) fn include(input: &Input, inc: &Include) -> Result<String, RenderError> {
    let (frag, ids) = chosen(input, inc)?;
    let body = if inc.sections.is_some() {
        let mut out = String::new();
        for id in ids {
            let html = section_html(&frag.html, id).ok_or_else(|| RenderError::MissingFragmentSection {
                id: inc.id.clone(),
                section: id.to_owned(),
            })?;
            out.push_str(html);
        }
        out
    } else {
        frag.html.clone()
    };
    Ok(format!(
        r#"<div class="fragment" data-fragment="{}">{body}</div>"#,
        esc(&frag.manifest.id)
    ))
}

/// CSS the included fragments need: each distinct tokens file once, then one `@font-face` per font file hash.
pub(crate) fn page_css(input: &Input) -> String {
    let mut out = String::new();
    let mut attrs = BTreeSet::new();
    for frag in input.fragments.values() {
        attrs.insert(frag.manifest.lang_attr.as_str());
    }
    for attr in attrs {
        let rules: Vec<String> = input
            .spec
            .languages
            .iter()
            .map(|l| format!(r#":root[lang="{c}"] [{attr}]:not([{attr}="{c}"])"#, c = l.code))
            .collect();
        if !rules.is_empty() {
            let _ = writeln!(out, "{}{{display:none}}", rules.join(","));
        }
    }
    let mut tokens_seen = BTreeSet::new();
    let mut fonts: BTreeMap<&str, (&FontRef, &[u8])> = BTreeMap::new();
    for frag in input.fragments.values() {
        let css = frag.style_css.trim();
        if !css.is_empty() && tokens_seen.insert(css) {
            out.push_str(css);
            out.push('\n');
        }
        for font in &frag.manifest.fonts {
            if let Some(bytes) = frag.fonts.get(&font.sha256) {
                fonts.entry(font.sha256.as_str()).or_insert((font, bytes));
            }
        }
    }
    for (font, bytes) in fonts.values() {
        let range = font
            .unicode_range
            .as_deref()
            .map_or_else(String::new, |r| format!("unicode-range:{};", r.trim()));
        let _ = writeln!(
            out,
            r#"@font-face{{font-family:"{family}";font-weight:{weight};font-style:{style};{range}font-display:swap;src:url(data:font/woff2;base64,{data}) format("woff2")}}"#,
            family = font.family,
            // a fragment with a bad weight does not pass the contract
            weight = font.weight.css().unwrap_or_else(|| "normal".to_owned()),
            style = font.style.as_deref().unwrap_or("normal"),
            data = base64(bytes),
        );
    }
    out
}

/// Standard base64 with padding.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk.first().copied().unwrap_or(0),
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for k in 0..4 {
            if k <= chunk.len() {
                let idx = usize::try_from((n >> (18 - 6 * k)) & 63).unwrap_or(0);
                out.push(char::from(ABC.get(idx).copied().unwrap_or(b'A')));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc_4648_vectors() {
        for (input, want) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), want);
        }
    }
}
