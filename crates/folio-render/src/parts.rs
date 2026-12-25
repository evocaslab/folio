//! Rendering of the blocks of a tab panel.

use std::fmt::Write as _;

use folio_core::{Block, Card, Feature, Input, MdSource, Start};

use crate::RenderError;
use crate::html::{esc, one, spans, split};
use folio_core::i18n::{FALLBACK_HEADING, FALLBACK_OPEN};

use crate::markdown::{fallback_note, to_html_noted};
use crate::ui::Interface;

/// Render one block. `lang` is `Some` inside a `lang_split`, where texts come in the current language only.
pub(crate) fn block(input: &Input, b: &Block, lang: Option<&str>) -> Result<String, RenderError> {
    let langs = &input.spec.languages;
    match b {
        Block::LangSplit(inner) => {
            let mut error = None;
            let out = split(langs, |l| {
                let mut s = String::new();
                for child in inner {
                    match block(input, child, Some(l)) {
                        Ok(h) => s.push_str(&h),
                        Err(e) => error = error.take().or(Some(e)),
                    }
                }
                s
            });
            error.map_or(Ok(out), Err)
        }
        Block::Plain(inner) => level(input, "plain", inner, lang),
        Block::Scientific(inner) => level(input, "scientific", inner, lang),
        Block::Heading { level, text, icon } => {
            let inner = lang.map_or_else(|| spans(text, langs), |l| one(text, l));
            let icon = icon.as_deref().map_or_else(String::new, crate::icons::svg);
            Ok(format!("<h{level}>{icon}{inner}</h{level}>"))
        }
        Block::Intro(heading) => {
            let l = in_split(lang, "intro")?;
            let src = source(input, l)?;
            Ok(format!(
                // h3: the lead card sits right under the panel's h2 (axe heading-order).
                r#"<div class="card lead"><h3>{}</h3>{}</div>"#,
                one(heading, l),
                to_html_noted(&src.intro, l, &note(input, l, &src.intro)?)?
            ))
        }
        Block::Section { n, level, start, icon } => section(input, lang, *n, *level, *start, icon.as_deref()),
        Block::Sections { numbers, level, start } => {
            let mut out = String::new();
            for n in numbers {
                out.push_str(&section(input, lang, *n, *level, *start, None)?);
            }
            Ok(out)
        }
        Block::Cards(cards) => {
            let l = in_split(lang, "cards")?;
            let mut out = String::from(r#"<div class="cards">"#);
            for card in cards {
                out.push_str(&render_card(card, l));
            }
            out.push_str("</div>");
            Ok(out)
        }
        Block::Include(inc) => crate::fragments::include(input, inc),
        Block::Decisions(items) => crate::items::decisions(input, items),
        Block::Questions(items) => crate::items::questions(input, items),
        Block::Glossary(g) => crate::glossary::block(input, &g.items),
        Block::Chart(c) => crate::chart::block(input, c),
        Block::Diagram(d) => crate::diagram::block(input, d),
        Block::Rules(r) => {
            let catalogue = r
                .catalogue
                .as_deref()
                .ok_or_else(|| RenderError::MissingCatalogue(r.from.clone()))?;
            crate::catalogue::block(input, catalogue)
        }
        Block::Features(feat) => {
            let out = features(input, &feat.items, in_split(lang, "features")?)?;
            Ok(if feat.filter {
                format!("<div data-filter>{out}</div>")
            } else {
                out
            })
        }
    }
}

/// A level block: its content in a `div data-lv` that the header switch shows or hides.
fn level(input: &Input, name: &str, inner: &[Block], lang: Option<&str>) -> Result<String, RenderError> {
    let mut out = format!(r#"<div data-lv="{name}">"#);
    for child in inner {
        out.push_str(&block(input, child, lang)?);
    }
    out.push_str("</div>");
    Ok(out)
}

/// The `features` block in `lang`: one card per feature, as a list item with no heading (the page outline stays the
/// document's), its name, a status chip and the summary.
fn features(input: &Input, items: &[Feature], lang: &str) -> Result<String, RenderError> {
    let ui = Interface::builtin()?;
    let langs: Vec<_> = input
        .spec
        .languages
        .iter()
        .filter(|l| l.code == lang)
        .cloned()
        .collect();
    let mut out = String::from(r#"<ul class="cards features">"#);
    for item in items {
        let status = ui.text(&format!("feature-{}", item.status.name()), None, &langs);
        let _ = write!(
            out,
            r#"<li class="card"><p class="feature"><b>{}</b> <span class="chip st-{}">{}</span></p><p>{}</p></li>"#,
            one(&item.name, lang),
            item.status.name(),
            one(&status, lang),
            one(&item.summary, lang),
        );
    }
    out.push_str("</ul>");
    Ok(out)
}

fn section(
    input: &Input,
    lang: Option<&str>,
    n: u32,
    level: u8,
    start: Start,
    icon: Option<&str>,
) -> Result<String, RenderError> {
    let l = in_split(lang, "section")?;
    let icon = icon.map_or_else(String::new, crate::icons::svg);
    let sec = source(input, l)?
        .sections
        .get(&n)
        .ok_or_else(|| RenderError::MissingSection {
            lang: l.to_owned(),
            number: n,
        })?;
    let body = to_html_noted(&sec.body, l, &note(input, l, &sec.body)?)?;
    // The markup is always open (readable without script); the script closes the folds that start closed.
    let closed = if start.is_open() { "" } else { r#" data-start="closed""# };
    let id = fold_id(n, l);
    let (heading, fallback) = match sec.heading.strip_suffix(FALLBACK_HEADING) {
        // a section heading still in English: marked, with the note under it
        Some(english) => (
            format!("<h{level} lang=\"en\">{icon}{}</h{level}>", esc(english.trim_end())),
            fallback_note(l, &note(input, l, &sec.heading)?),
        ),
        None => (
            format!("<h{level}>{icon}{}</h{level}>", esc(&sec.heading)),
            String::new(),
        ),
    };
    Ok(format!(
        "<details class=\"fold\" id=\"{id}\" open{closed}><summary>{heading}</summary>\n{fallback}{body}</details>"
    ))
}

/// The id of a section's fold: one per language, since every language renders its own copy.
fn fold_id(n: u32, lang: &str) -> String {
    format!("sec-{n}-{}", esc(lang))
}

/// The section numbers of `blocks` in order, also inside wrapper blocks.
fn section_numbers(blocks: &[Block], out: &mut Vec<u32>) {
    for b in blocks {
        match b {
            Block::Section { n, .. } => out.push(*n),
            Block::Sections { numbers, .. } => out.extend(numbers),
            other => section_numbers(other.children().unwrap_or_default(), out),
        }
    }
}

/// A tab's contents list: the headings of its section blocks as links to their folds, one list per language.
/// Empty when the tab has no section block.
pub(crate) fn contents(input: &Input, blocks: &[Block]) -> Result<String, RenderError> {
    let mut numbers = Vec::new();
    section_numbers(blocks, &mut numbers);
    if numbers.is_empty() {
        return Ok(String::new());
    }
    let langs = &input.spec.languages;
    let ui = Interface::builtin()?;
    let label = ui.text("contents", None, langs);
    let mut error = None;
    let out = split(langs, |l| {
        let mut items = String::new();
        for n in &numbers {
            match source(input, l).and_then(|s| {
                s.sections.get(n).ok_or_else(|| RenderError::MissingSection {
                    lang: l.to_owned(),
                    number: *n,
                })
            }) {
                Ok(sec) => {
                    let title = sec.heading.strip_suffix(FALLBACK_HEADING).unwrap_or(&sec.heading);
                    let _ = write!(
                        items,
                        "<li><a href=\"#{}\">{}</a></li>",
                        fold_id(*n, l),
                        esc(title.trim_end())
                    );
                }
                Err(e) => error = error.take().or(Some(e)),
            }
        }
        format!(
            r#"<nav class="contents" aria-label="{}"><ol>{items}</ol></nav>"#,
            one(&label, l)
        )
    });
    error.map_or(Ok(out), Err)
}

/// The fold buttons of a tab (collapse all, expand all), hidden until the script shows them; empty when the tab has
/// no fold.
pub(crate) fn fold_bar(input: &Input, body: &str) -> Result<String, RenderError> {
    if !body.contains(r#"<details class="fold""#) {
        return Ok(String::new());
    }
    let langs = &input.spec.languages;
    let ui = Interface::builtin()?;
    let mut out = String::from(r#"<div class="foldbar" hidden>"#);
    for (action, key) in [("collapse", "collapse-all"), ("expand", "expand-all")] {
        let _ = write!(
            out,
            r#"<button type="button" class="tb" data-folds="{action}">{}</button>"#,
            spans(&ui.text(key, None, langs), langs)
        );
    }
    out.push_str("</div>");
    Ok(out)
}

/// The interface text "not yet translated" in `lang` when `md` has a fallback mark, else empty (the common case
/// parses no interface map).
fn note(input: &Input, lang: &str, md: &str) -> Result<String, RenderError> {
    if !md.contains(FALLBACK_OPEN) && !md.ends_with(FALLBACK_HEADING) {
        return Ok(String::new());
    }
    let ui = Interface::builtin()?;
    let langs: Vec<_> = input
        .spec
        .languages
        .iter()
        .filter(|l| l.code == lang)
        .cloned()
        .collect();
    Ok(ui
        .text("untranslated", None, &langs)
        .get(lang)
        .cloned()
        .unwrap_or_default())
}

fn render_card(card: &Card, lang: &str) -> String {
    let mut out = String::from(r#"<div class="card">"#);
    for part in card {
        let _ = write!(out, "<h4>{}</h4>", one(&part.heading, lang));
        if let Some(text) = &part.text {
            match &part.class {
                Some(c) => {
                    let _ = write!(out, r#"<p class="{}">{}</p>"#, esc(c), one(text, lang));
                }
                None => {
                    let _ = write!(out, "<p>{}</p>", one(text, lang));
                }
            }
        }
        if !part.chips.is_empty() {
            out.push_str(r#"<ul class="chips">"#);
            for chip in &part.chips {
                let state = chip
                    .state()
                    .map_or_else(String::new, |s| format!(r#" data-state="{}""#, s.key()));
                let _ = write!(out, r#"<li class="chip"{state}>{}</li>"#, one(chip.text(), lang));
            }
            out.push_str("</ul>");
        }
    }
    out.push_str("</div>");
    out
}

fn in_split<'a>(lang: Option<&'a str>, kind: &'static str) -> Result<&'a str, RenderError> {
    lang.ok_or(RenderError::OutsideSplit(kind))
}

fn source<'a>(input: &'a Input, lang: &str) -> Result<&'a MdSource, RenderError> {
    input
        .sources
        .get(lang)
        .ok_or_else(|| RenderError::MissingSource(lang.to_owned()))
}
