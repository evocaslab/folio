//! English-first translation units (schema 2).
//!
//! A schema-2 page writes every text and its Markdown source in English only. Each other language has unit files
//! beside the spec, one per document: `i18n/<lang>/spec.yaml` for the spec's texts and `i18n/<lang>/<stem>.yaml`
//! for the Markdown source `<stem>.md`. A unit is `{id, src, text, state}`: `id` is the key of the English text, `src`
//! the first 12 hex digits of the SHA-256 of the normalised English text it translates ([`src_hash`]), so an edit of
//! the English makes the unit stale. The unit, its hash and the parsing of a unit file come from the
//! `evocaslab-folio-units` crate, which other tools use to read these files; they are re-exported here.
//!
//! Keys: a spec text's key is its YAML path ([`spec_texts_mut`]): `title`, `ui.footer`, `tabs.<tab id>.label`,
//! `tabs.<tab id>.<block>.<inner>.intro`, a decision's or question's texts under its own id (`D-1.why`), and a
//! feature's from a `features` file under its id (`features.f.backlog.summary`), a glossary entry's under its id
//! (`glossary.gate.def`, `glossary.gate.term`). A
//! Markdown block (text between blank lines, a fenced code block kept whole) is keyed by its section number:
//! `s<N>.h` for the `## N. Title` line, `s<N>.b<k>` for the k-th block after it, `top.b<k>` before the first section
//! ([`md_blocks`]). Section numbers are what the spec already names, so a reworded heading keeps its keys. Keys move
//! with the number, so [`update`] matches whole sections by hash first: an inserted or renumbered section moves the
//! units of the sections after it instead of dropping them (no `{#id}` anchors needed in the source).

use std::collections::{BTreeMap, BTreeSet};

pub use folio_units::{ParseError, Unit, UnitState, is_src_hash, parse_units, src_hash};
use serde::Serialize;

use crate::check::Finding;
use crate::model::{Block, LangStatus, SOURCE_LANG, Spec, Text};
use crate::source::step_fence;

/// A unit is stale (its English changed) or missing: an error for a `required` language, a warning for `draft`.
pub const I18N_STALE: &str = "i18n-stale";
/// A unit names no English text, repeats an id, or has a malformed `src`.
pub const I18N_ORPHAN: &str = "i18n-orphan";

/// Marks where a Markdown block that falls back to English starts and ends in a rebuilt source: each is a block of
/// its own, an HTML comment the renderer turns into a `div` with `lang="en"` (it escapes every other raw HTML). The
/// private-use character keeps an author's own comment from matching.
pub const FALLBACK_OPEN: &str = "<!--\u{E000}folio-fallback-->";
/// The end of a fallback block (see [`FALLBACK_OPEN`]).
pub const FALLBACK_CLOSE: &str = "<!--\u{E000}/folio-fallback-->";
/// Ends a `## N.` heading line that falls back to English: a section heading cannot be wrapped, since the source is
/// split into sections at those lines.
pub const FALLBACK_HEADING: char = '\u{E000}';

/// Folder of the unit files, beside the spec.
pub const I18N_DIR: &str = "i18n";
/// Unit document name of the spec's texts (`i18n/<lang>/spec.yaml`).
pub const SPEC_DOC: &str = "spec";

/// One English text to translate, with its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The key.
    pub id: String,
    /// The English text.
    pub text: String,
}

/// Split Markdown into keyed blocks (see the module docs), in order.
#[must_use]
pub fn md_blocks(md: &str) -> Vec<Source> {
    let mut chunks: Vec<String> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    let mut fence = None;
    for line in md.lines() {
        let was_fenced = fence.is_some();
        step_fence(&mut fence, line);
        // the opening and closing lines belong to the block too
        if was_fenced || fence.is_some() {
            cur.push(line);
            continue;
        }
        // a section heading starts a block even without a blank line before it, as the page's sections do
        let blank = line.trim().is_empty();
        if (blank || line.starts_with("## ")) && !cur.is_empty() {
            chunks.push(cur.join("\n"));
            cur.clear();
        }
        if !blank {
            cur.push(line);
        }
    }
    if !cur.is_empty() {
        chunks.push(cur.join("\n"));
    }

    let mut out = Vec::with_capacity(chunks.len());
    let mut section = "top".to_owned();
    let mut k = 0_usize;
    for (i, chunk) in chunks.into_iter().enumerate() {
        if let Some(head) = chunk.strip_prefix("## ") {
            let num: String = head.chars().take_while(char::is_ascii_digit).collect();
            // only `12.` is a section number; `2026 Q1` is a heading that starts with digits
            let numbered = !num.is_empty() && head.trim_start_matches(&num).trim_start().starts_with('.');
            section = if numbered { format!("s{num}") } else { format!("x{i}") };
            k = 0;
            // a heading with text right under it (no blank line) is two units
            let (line, rest) = chunk.split_once('\n').unwrap_or((&chunk, ""));
            out.push(Source {
                id: format!("{section}.h"),
                text: line.to_owned(),
            });
            if !rest.trim().is_empty() {
                k = 1;
                out.push(Source {
                    id: format!("{section}.b1"),
                    text: rest.to_owned(),
                });
            }
        } else {
            k += 1;
            out.push(Source {
                id: format!("{section}.b{k}"),
                text: chunk,
            });
        }
    }
    out
}

/// Join blocks back into Markdown, one blank line between them.
#[must_use]
pub fn md_join<'a>(blocks: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = blocks.into_iter().collect::<Vec<_>>().join("\n\n");
    out.push('\n');
    out
}

/// Call `f` with the key and a mutable reference of every text of `spec` that is translated through units (titles,
/// interface overrides, tab labels and every text in the tab blocks), in document order.
pub fn spec_texts_mut(spec: &mut Spec, f: &mut dyn FnMut(&str, &mut Text)) {
    f("title", &mut spec.title);
    if let Some(t) = &mut spec.tagline {
        f("tagline", t);
    }
    let ui = &mut spec.ui;
    for (key, t) in [
        ("ui.skip", &mut ui.skip),
        ("ui.tabs", &mut ui.tabs),
        ("ui.lang", &mut ui.lang),
        ("ui.theme", &mut ui.theme),
        ("ui.print", &mut ui.print),
        ("ui.footer", &mut ui.footer),
        ("ui.version", &mut ui.version),
    ] {
        if let Some(t) = t {
            f(key, t);
        }
    }
    if let Some(site) = &mut spec.site {
        f("site.description", &mut site.description);
        if let Some(home) = &mut site.home {
            f("site.home.label", &mut home.label);
        }
        for (key, links) in [("menu", &mut site.menu), ("footer", &mut site.footer)] {
            for (i, link) in links.iter_mut().enumerate() {
                f(&format!("site.{key}.{i}"), &mut link.label);
            }
        }
    }
    for tab in &mut spec.tabs {
        let at = format!("tabs.{}", tab.id);
        f(&format!("{at}.label"), &mut tab.label);
        blocks_mut(&at, &mut tab.blocks, f);
    }
}

fn blocks_mut(at: &str, blocks: &mut [Block], f: &mut dyn FnMut(&str, &mut Text)) {
    for (i, block) in blocks.iter_mut().enumerate() {
        let p = format!("{at}.{i}");
        match block {
            Block::LangSplit(inner) | Block::Plain(inner) | Block::Scientific(inner) => blocks_mut(&p, inner, f),
            Block::Heading { text, .. } => f(&format!("{p}.heading"), text),
            Block::Intro(t) => f(&format!("{p}.intro"), t),
            Block::Cards(cards) => {
                for (c, card) in cards.iter_mut().enumerate() {
                    for (k, part) in card.iter_mut().enumerate() {
                        let q = format!("{p}.cards.{c}.{k}");
                        f(&format!("{q}.heading"), &mut part.heading);
                        if let Some(t) = &mut part.text {
                            f(&format!("{q}.text"), t);
                        }
                        for (j, chip) in part.chips.iter_mut().enumerate() {
                            f(&format!("{q}.chips.{j}"), chip.text_mut());
                        }
                    }
                }
            }
            Block::Decisions(items) => {
                for d in items {
                    let q = d.id.clone();
                    f(&format!("{q}.title"), &mut d.title);
                    f(&format!("{q}.text"), &mut d.text);
                    f(&format!("{q}.why"), &mut d.why);
                    for (k, alt) in d.alternatives.iter_mut().enumerate() {
                        f(&format!("{q}.alternatives.{k}"), alt);
                    }
                }
            }
            Block::Questions(items) => {
                for q in items {
                    let id = q.id.clone();
                    f(&format!("{id}.text"), &mut q.text);
                    if let Some(t) = &mut q.default {
                        f(&format!("{id}.default"), t);
                    }
                    if let Some(t) = &mut q.answer {
                        f(&format!("{id}.answer"), t);
                    }
                }
            }
            Block::Features(feat) => {
                for item in &mut feat.items {
                    f(&format!("features.{}.name", item.id), &mut item.name);
                    f(&format!("features.{}.summary", item.id), &mut item.summary);
                }
            }
            Block::Glossary(g) => {
                for item in &mut g.items {
                    f(&format!("glossary.{}.term", item.id), &mut item.name);
                    f(&format!("glossary.{}.def", item.id), &mut item.def);
                }
            }
            Block::Chart(c) => {
                f(&format!("{p}.chart.title"), &mut c.title);
                f(&format!("{p}.chart.summary"), &mut c.summary);
                f(&format!("{p}.chart.x"), &mut c.x.label);
                f(&format!("{p}.chart.y"), &mut c.y.label);
            }
            Block::Diagram(d) => {
                f(&format!("{p}.diagram.title"), &mut d.title);
                f(&format!("{p}.diagram.summary"), &mut d.summary);
            }
            // a checker's export is its own English text, not a text of the page
            Block::Section { .. } | Block::Sections { .. } | Block::Include(_) | Block::Rules(_) => {}
        }
    }
}

/// The texts of `spec` in `lang` (the English ones with [`SOURCE_LANG`]), keyed. Texts with no English are left out:
/// they have nothing to translate.
#[must_use]
pub fn spec_sources(spec: &Spec, lang: &str) -> Vec<Source> {
    let mut copy = spec.clone();
    let mut out = Vec::new();
    spec_texts_mut(&mut copy, &mut |id, t| {
        if t.get(SOURCE_LANG).is_some_and(|s| !s.trim().is_empty())
            && let Some(s) = t.get(lang)
        {
            out.push(Source {
                id: id.to_owned(),
                text: s.clone(),
            });
        }
    });
    out
}

/// Set `lang` in every text of `spec` from `texts` by key; a text with no entry gets its English.
pub fn fill_spec(spec: &mut Spec, lang: &str, texts: &BTreeMap<String, String>) {
    spec_texts_mut(spec, &mut |id, t| {
        if let Some(s) = texts.get(id).or_else(|| t.get(SOURCE_LANG)).cloned() {
            t.insert(lang.to_owned(), s);
        }
    });
}

/// Keep only the English of every text of `spec` (`folio i18n import`).
pub fn english_only(spec: &mut Spec) {
    spec_texts_mut(spec, &mut |_, t| t.retain(|k, _| k == SOURCE_LANG));
}

/// Rebuild Markdown in another language: every English block replaced by its translation from `texts`.
#[must_use]
pub fn md_rebuild(blocks: &[Source], texts: &BTreeMap<String, String>) -> String {
    md_join(
        blocks
            .iter()
            .map(|b| texts.get(&b.id).map_or(b.text.as_str(), String::as_str)),
    )
}

/// [`md_rebuild`], with every block in `fallback` (it shows the English) marked for the renderer: a `## ` heading
/// gets [`FALLBACK_HEADING`] at its end, any other block sits between [`FALLBACK_OPEN`] and [`FALLBACK_CLOSE`]. The
/// document's `# ` title is never marked (the page does not show it).
#[must_use]
pub fn md_rebuild_marked(blocks: &[Source], texts: &BTreeMap<String, String>, fallback: &BTreeSet<&str>) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(blocks.len());
    for b in blocks {
        let text = texts.get(&b.id).map_or(b.text.as_str(), String::as_str);
        if !fallback.contains(b.id.as_str()) || text.starts_with("# ") {
            parts.push(text.to_owned());
        } else if text.starts_with("## ") {
            parts.push(format!("{text} {FALLBACK_HEADING}"));
        } else {
            parts.push(FALLBACK_OPEN.to_owned());
            parts.push(text.to_owned());
            parts.push(FALLBACK_CLOSE.to_owned());
        }
    }
    md_join(parts.iter().map(String::as_str))
}

/// The keys of `sources` that have no current unit in `file`: [`translate`] gives them the English.
#[must_use]
pub fn fallback_ids<'a>(sources: &'a [Source], file: &UnitFile) -> BTreeSet<&'a str> {
    let current: BTreeSet<(&str, &str)> = file.units.iter().map(|u| (u.id.as_str(), u.src.as_str())).collect();
    sources
        .iter()
        .filter(|s| !current.contains(&(s.id.as_str(), src_hash(&s.text).as_str())))
        .map(|s| s.id.as_str())
        .collect()
}

/// One document's units in one language, with the file they were read from (for finding paths).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitFile {
    /// Path relative to the page folder (`i18n/uk/overview.yaml`).
    pub path: String,
    /// The units, as read.
    pub units: Vec<Unit>,
}

/// The translation of each English text in one language, and the findings: the text is the unit's when it is
/// current, else the English (stale or missing, [`I18N_STALE`]); bad units are [`I18N_ORPHAN`].
#[must_use]
pub fn translate(
    sources: &[Source],
    file: &UnitFile,
    status: LangStatus,
    lang: &str,
) -> (BTreeMap<String, String>, Vec<Finding>) {
    let mut found = Vec::new();
    let known: BTreeSet<&str> = sources.iter().map(|s| s.id.as_str()).collect();
    let mut by_id: BTreeMap<&str, &Unit> = BTreeMap::new();
    for u in &file.units {
        let at = format!("{}:{}", file.path, u.id);
        if !known.contains(u.id.as_str()) {
            found.push(Finding::new(
                I18N_ORPHAN,
                at,
                "names no English text (run `folio i18n update`)",
            ));
        } else if !is_src_hash(&u.src) {
            found.push(Finding::new(
                I18N_ORPHAN,
                at,
                format!("src {:?} is not 12 hex digits", u.src),
            ));
        } else if by_id.insert(u.id.as_str(), u).is_some() {
            found.push(Finding::new(I18N_ORPHAN, at, "appears twice"));
        }
    }
    let mut out = BTreeMap::new();
    for s in sources {
        let unit = by_id.get(s.id.as_str());
        let current = unit.filter(|u| u.src == src_hash(&s.text));
        if let Some(u) = current {
            out.insert(s.id.clone(), u.text.clone());
            continue;
        }
        out.insert(s.id.clone(), s.text.clone());
        let what = if unit.is_some() {
            "stale: the English changed since it was translated"
        } else {
            "missing"
        };
        let message = format!("{lang} {what} (`folio i18n todo --lang {lang}`)");
        let at = format!("{}:{}", file.path, s.id);
        found.push(match status {
            LangStatus::Required => Finding::new(I18N_STALE, at, message),
            LangStatus::Draft => Finding::warning(I18N_STALE, at, format!("{message}; the page shows English")),
        });
    }
    (out, found)
}

/// The key prefix of a unit id: its section (`s2` of `s2.b1`).
fn section_of(id: &str) -> &str {
    id.rsplit_once('.').map_or("", |(s, _)| s)
}

/// Is `id` a section heading's key (`s2.h`)?
fn is_heading(id: &str) -> bool {
    id.rsplit_once('.').is_some_and(|(_, k)| k == "h")
}

/// `text` with the number of its leading `## N.` replaced by `num`; `None` when it has no such number.
fn renumbered(text: &str, num: &str) -> Option<String> {
    let rest = text.strip_prefix("## ")?;
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let after = rest.get(digits..)?;
    (digits > 0 && after.starts_with('.')).then(|| format!("## {num}{after}"))
}

/// Does source `s` hold the English that unit `u` of old section `old` translated? A heading also matches when only
/// its section number changed.
fn holds(s: &Source, u: &Unit, old: &str) -> bool {
    if src_hash(&s.text) == u.src {
        return true;
    }
    let num = old.strip_prefix('s').unwrap_or_default();
    is_heading(&u.id) && is_heading(&s.id) && renumbered(&s.text, num).is_some_and(|t| src_hash(&t) == u.src)
}

/// Where each old section of `units` went: the new section holding most of its English (see [`holds`]), each new
/// section taken once, an unmoved section winning a tie. A section that matches nothing is left out.
fn section_moves(sources: &[Source], units: &[Unit]) -> BTreeMap<String, String> {
    let mut olds: Vec<&str> = Vec::new();
    for u in units {
        if !olds.contains(&section_of(&u.id)) {
            olds.push(section_of(&u.id));
        }
    }
    let mut news: Vec<&str> = Vec::new();
    for s in sources {
        if !news.contains(&section_of(&s.id)) {
            news.push(section_of(&s.id));
        }
    }
    let mut pairs: Vec<(usize, bool, &str, &str)> = Vec::new();
    // the empty section is the keys without a dot (`title`): they are not a section and never move
    for old in olds.iter().filter(|s| !s.is_empty()) {
        for new in news.iter().filter(|s| !s.is_empty()) {
            let score = units
                .iter()
                .filter(|u| section_of(&u.id) == *old)
                .filter(|u| sources.iter().any(|s| section_of(&s.id) == *new && holds(s, u, old)))
                .count();
            if score > 0 {
                pairs.push((score, old == new, old, new));
            }
        }
    }
    // highest score first, then the unmoved pair; the sort is stable, so English order breaks the rest
    pairs.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let mut moves = BTreeMap::new();
    let mut taken = BTreeSet::new();
    for (_, _, old, new) in pairs {
        if !moves.contains_key(old) && taken.insert(new) {
            moves.insert(old.to_owned(), new.to_owned());
        }
    }
    moves
}

/// `units` with each key moved to its section's new place ([`section_moves`]). A heading whose number alone changed
/// takes the new number in its translation and the hash of its new English, so it stays current. The units of a
/// section that went nowhere and whose place another section takes are left out: they must not pass as its old text.
fn follow_sections(sources: &[Source], units: &[Unit]) -> Vec<Unit> {
    let moves = section_moves(sources, units);
    units
        .iter()
        .filter(|u| {
            let old = section_of(&u.id);
            moves.contains_key(old) || !moves.values().any(|new| new == old)
        })
        .map(|u| {
            let old = section_of(&u.id);
            let Some(new) = moves.get(old) else {
                return u.clone();
            };
            let id = format!("{new}{}", u.id.get(old.len()..).unwrap_or_default());
            let mut unit = Unit { id, ..u.clone() };
            let heading = sources.iter().find(|s| s.id == unit.id && is_heading(&s.id));
            if let Some(s) = heading.filter(|s| src_hash(&s.text) != u.src && holds(s, u, old)) {
                let num = new.strip_prefix('s').unwrap_or_default();
                if let Some(text) = renumbered(&u.text, num) {
                    unit.text = text;
                    unit.src = src_hash(&s.text);
                }
            }
            unit
        })
        .collect()
}

/// Units for `sources` from an older set: each kept unit follows its English text. First each section's units follow
/// the section to where most of its English now is, so inserting or renumbering a section keeps the units of the
/// others (a heading whose number alone changed is renumbered in its translation too). Then a unit whose key is gone
/// or whose hash no longer matches its key's text moves to the text with its old hash in the same section, so a
/// translation follows its paragraph when blocks are inserted; what still names no text is dropped. Returned in
/// English order, with the number of dropped units.
#[must_use]
pub fn update(sources: &[Source], units: &[Unit]) -> (Vec<Unit>, usize) {
    let followed = follow_sections(sources, units);
    let mut dropped = units.len() - followed.len();
    let units = &followed[..];
    let current = |u: &Unit| sources.iter().any(|s| s.id == u.id && src_hash(&s.text) == u.src);
    let mut placed: BTreeMap<String, Unit> = BTreeMap::new();
    for u in units.iter().filter(|u| current(u)) {
        placed.entry(u.id.clone()).or_insert_with(|| u.clone());
    }
    let section = |id: &str| id.rsplit_once('.').map_or(String::new(), |(s, _)| s.to_owned());
    let mut left = Vec::new();
    for u in units.iter().filter(|u| !current(u)) {
        let moved = sources
            .iter()
            // a key without a dot (`title`) is in no section and never moves
            .find(|s| {
                !section(&u.id).is_empty()
                    && !placed.contains_key(&s.id)
                    && section(&s.id) == section(&u.id)
                    && src_hash(&s.text) == u.src
            });
        match moved {
            Some(s) => {
                placed.insert(
                    s.id.clone(),
                    Unit {
                        id: s.id.clone(),
                        ..u.clone()
                    },
                );
            }
            None => left.push(u),
        }
    }
    for u in left {
        if sources.iter().any(|s| s.id == u.id) && !placed.contains_key(&u.id) {
            // still the same key: kept, stale, so `todo` shows the old translation
            placed.insert(u.id.clone(), u.clone());
        } else {
            dropped += 1;
        }
    }
    let ordered = sources.iter().filter_map(|s| placed.remove(&s.id)).collect();
    (ordered, dropped)
}

/// One entry of `folio i18n todo`: a text whose unit is stale or missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Todo {
    /// Unit document (`overview`, or a Markdown stem).
    pub doc: String,
    /// Key.
    pub id: String,
    /// The English to translate.
    pub en: String,
    /// The stale translation, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old: Option<String>,
}

/// The texts of `sources` whose unit in `units` is stale or missing.
#[must_use]
pub fn todo(doc: &str, sources: &[Source], units: &[Unit]) -> Vec<Todo> {
    sources
        .iter()
        .filter_map(|s| {
            let unit = units.iter().find(|u| u.id == s.id);
            if unit.is_some_and(|u| u.src == src_hash(&s.text)) {
                return None;
            }
            Some(Todo {
                doc: doc.to_owned(),
                id: s.id.clone(),
                en: s.text.clone(),
                old: unit.map(|u| u.text.clone()),
            })
        })
        .collect()
}

/// Write translations into `units`: each `(id, text)` gets the current hash of its English text and state
/// `translated`. Returned in English order.
///
/// # Errors
///
/// The first id that names no English text.
pub fn set(sources: &[Source], units: &[Unit], new: &[(String, String)]) -> Result<Vec<Unit>, String> {
    let mut by_id: BTreeMap<String, Unit> = units.iter().map(|u| (u.id.clone(), u.clone())).collect();
    for (id, text) in new {
        let s = sources
            .iter()
            .find(|s| &s.id == id)
            .ok_or_else(|| format!("{id} names no English text"))?;
        by_id.insert(
            id.clone(),
            Unit {
                id: id.clone(),
                src: src_hash(&s.text),
                text: text.clone(),
                state: UnitState::Translated,
            },
        );
    }
    let ordered: Vec<Unit> = sources.iter().filter_map(|s| by_id.remove(&s.id)).collect();
    Ok(ordered)
}

/// Units for one language from parallel texts (`folio i18n import`): every English text whose key has a text in
/// `other`, current.
#[must_use]
pub fn import(sources: &[Source], other: &[Source]) -> Vec<Unit> {
    sources
        .iter()
        .filter_map(|s| {
            let t = other.iter().find(|o| o.id == s.id)?;
            Some(Unit {
                id: s.id.clone(),
                src: src_hash(&s.text),
                text: t.text.clone(),
                state: UnitState::Translated,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(id: &str, text: &str) -> Source {
        Source {
            id: id.to_owned(),
            text: text.to_owned(),
        }
    }

    fn unit(id: &str, en: &str, text: &str) -> Unit {
        Unit {
            id: id.to_owned(),
            src: src_hash(en),
            text: text.to_owned(),
            state: UnitState::Translated,
        }
    }

    #[test]
    fn hash_ignores_trailing_space_and_line_ends() {
        assert_eq!(src_hash("a  \r\nb\n"), src_hash("a\nb"));
        assert_ne!(src_hash("a"), src_hash("b"));
        assert!(is_src_hash(&src_hash("x")));
    }

    #[test]
    fn the_breadcrumb_label_of_a_site_is_translated() {
        let mut spec: Spec = serde_json::from_value(serde_json::json!({
            "name": "T", "languages": [{"code": "en", "label": "En", "name": "English"}],
            "title": "T", "sources": "OVERVIEW.md", "tabs": [],
            "site": {"url": "https://example.org/", "description": "D",
                "home": {"label": "Up", "href": "https://example.org/"}}
        }))
        .unwrap();
        let ids: Vec<String> = spec_sources(&spec, "en").into_iter().map(|s| s.id).collect();
        assert!(ids.contains(&"site.home.label".to_owned()), "{ids:?}");
        fill_spec(&mut spec, "uk", &BTreeMap::new());
        let home = spec.site.and_then(|s| s.home).unwrap();
        assert_eq!(home.label.get("uk").map(String::as_str), Some("Up"));
    }

    #[test]
    fn fences_open_and_close_as_commonmark_reads_them() {
        let ids = |md: &str| md_blocks(md).into_iter().map(|b| b.id).collect::<Vec<_>>();
        // inline backticks open no fence
        assert_eq!(ids("```x``` is inline\n\n## 1. One\n"), ["top.b1", "s1.h"]);
        // a shorter fence does not close a longer one
        assert_eq!(ids("````md\n```\n\nstill code\n````\n\nafter\n"), ["top.b1", "top.b2"]);
        // headings that only start with digits keep apart
        let found = ids("## 2026 Q1\n\n## 2026 Q2\n");
        assert_ne!(found[0], found[1], "{found:?}");
    }

    #[test]
    fn blocks_follow_section_numbers_and_keep_fences_whole() {
        let md = "# T\n\nIntro.\n\n## 1. One\n\nPara.\n\n```\na\n\nb\n```\n\n## 2. Two\nBody.\n";
        let ids: Vec<String> = md_blocks(md).into_iter().map(|b| b.id).collect();
        assert_eq!(ids, ["top.b1", "top.b2", "s1.h", "s1.b1", "s1.b2", "s2.h", "s2.b1"]);
        let fence = &md_blocks(md)[4].text;
        assert_eq!(fence, "```\na\n\nb\n```");
    }

    #[test]
    fn translate_uses_current_units_and_flags_stale_missing_orphans() {
        let sources = [src("a", "One"), src("b", "Two"), src("c", "Three")];
        let file = UnitFile {
            path: "i18n/uk/overview.yaml".to_owned(),
            units: vec![
                unit("a", "One", "Один"),
                unit("b", "Old two", "Два"),
                unit("z", "Gone", "Нема"),
            ],
        };
        let (texts, found) = translate(&sources, &file, LangStatus::Required, "uk");
        assert_eq!(texts["a"], "Один");
        assert_eq!(texts["b"], "Two");
        let codes: Vec<(&str, &str, bool)> = found.iter().map(|f| (f.code, f.path.as_str(), f.warning)).collect();
        assert_eq!(
            codes,
            [
                (I18N_ORPHAN, "i18n/uk/overview.yaml:z", false),
                (I18N_STALE, "i18n/uk/overview.yaml:b", false),
                (I18N_STALE, "i18n/uk/overview.yaml:c", false),
            ]
        );
        let (_, draft) = translate(&sources, &file, LangStatus::Draft, "uk");
        assert!(draft.iter().filter(|f| f.code == I18N_STALE).all(|f| f.warning));
    }

    #[test]
    fn update_moves_a_unit_with_its_paragraph() {
        // a paragraph was inserted before s1.b1: the old s1.b1 is now s1.b2
        let sources = [src("s1.b1", "New."), src("s1.b2", "Old."), src("s2.b1", "Else.")];
        let units = [unit("s1.b1", "Old.", "Старий."), unit("s9.b1", "Gone.", "Нема.")];
        let (out, dropped) = update(&sources, &units);
        assert_eq!(out, [unit("s1.b2", "Old.", "Старий.")]);
        assert_eq!(dropped, 1);
    }

    #[test]
    fn update_follows_a_renumbered_section() {
        // a new section 2 was inserted: the old 2 is now 3, its heading renumbered
        let sources = [
            src("s1.h", "## 1. One"),
            src("s1.b1", "A."),
            src("s2.h", "## 2. New"),
            src("s2.b1", "Fresh."),
            src("s3.h", "## 3. Two"),
            src("s3.b1", "B."),
        ];
        let units = [
            unit("s1.h", "## 1. One", "## 1. Один"),
            unit("s1.b1", "A.", "А."),
            unit("s2.h", "## 2. Two", "## 2. Два"),
            unit("s2.b1", "B.", "Б."),
        ];
        let (out, dropped) = update(&sources, &units);
        assert_eq!(
            out,
            [
                unit("s1.h", "## 1. One", "## 1. Один"),
                unit("s1.b1", "A.", "А."),
                unit("s3.h", "## 3. Two", "## 3. Два"),
                unit("s3.b1", "B.", "Б."),
            ]
        );
        assert_eq!(dropped, 0);
        let open: Vec<String> = todo("OVERVIEW", &sources, &out).into_iter().map(|t| t.id).collect();
        assert_eq!(open, ["s2.h", "s2.b1"]);
    }

    #[test]
    fn todo_and_set_round_trip() {
        let sources = [src("a", "One"), src("b", "Two")];
        let units = [unit("a", "Uno", "Один")];
        let open = todo("overview", &sources, &units);
        assert_eq!(open.len(), 2);
        assert_eq!(open[0].old.as_deref(), Some("Один"));
        let answers: Vec<(String, String)> = open.iter().map(|t| (t.id.clone(), format!("uk {}", t.en))).collect();
        let done = set(&sources, &units, &answers).unwrap_or_default();
        assert_eq!(todo("overview", &sources, &done), []);
        assert_eq!(done[1].text, "uk Two");
        assert!(set(&sources, &units, &[("zz".to_owned(), "x".to_owned())]).is_err());
    }

    #[test]
    fn a_section_heading_starts_a_block_without_a_blank_line() {
        let ids: Vec<String> = md_blocks("# T\n\n## 1. One\nFirst.\n## 2. Two\nSecond.\n")
            .into_iter()
            .map(|b| b.id)
            .collect();
        assert_eq!(ids, ["top.b1", "s1.h", "s1.b1", "s2.h", "s2.b1"]);
    }

    #[test]
    fn update_keeps_a_top_level_text_another_section_now_holds() {
        let sources = [src("title", "Acme Overview"), src("tabs.summary.label", "Overview")];
        let units = [unit("title", "Overview", "Огляд")];
        assert_eq!(update(&sources, &units), (units.to_vec(), 0));
    }

    #[test]
    fn update_drops_the_units_of_a_deleted_section_whose_number_another_takes() {
        // section 2 was deleted, 3 took its number and its paragraph was edited
        let sources = [src("s2.h", "## 2. Kept"), src("s2.b1", "Edited.")];
        let units = [
            unit("s2.h", "## 2. Gone", "## 2. Зник"),
            unit("s2.b1", "Deleted.", "Видалений."),
            unit("s3.h", "## 3. Kept", "## 3. Лишився"),
            unit("s3.b1", "Before.", "Був."),
        ];
        let (out, dropped) = update(&sources, &units);
        assert_eq!(
            out,
            [
                unit("s2.h", "## 2. Kept", "## 2. Лишився"),
                unit("s2.b1", "Before.", "Був."),
            ]
        );
        assert_eq!(dropped, 2);
    }

    #[test]
    fn update_does_not_move_a_title_onto_the_tagline() {
        let sources = [src("title", "Acme Docs"), src("tagline", "Acme")];
        let units = [unit("title", "Acme", "Акме")];
        assert_eq!(update(&sources, &units), (units.to_vec(), 0));
    }
}
