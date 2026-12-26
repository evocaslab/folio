//! The glossary: the block's HTML (one filterable list per language, with an A-Z strip) and the linker that turns the
//! first use of each term in a section into a link to its entry.
//!
//! The linker runs over the HTML of a tab panel after it is rendered. It follows the tags just enough to know the
//! language of each text node (the nearest `lang` attribute: every language of the page sits in a `div` or `span`
//! with one) and where it must stay out: headings, links, code, buttons, the table of contents, an included fragment
//! (`data-fragment`) and the glossary itself (`data-glossary`, where only `[[id]]` markers resolve). A section is the
//! text from one `h2` or `h3` to the next, and a tab panel starts one. In each section and language a term links
//! once: the first whole-word, case-insensitive match of its term or `match` patterns, or the first `[[id]]` marker
//! (`[[id|shown text]]` names the words to show). Later markers show as plain words. A marker whose id is no entry
//! stays as written and is reported, as is each entry that was never linked ([`Report`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use folio_core::glossary::is_term_id;
use folio_core::{Input, Language, Term, start_tags};

use crate::RenderError;
use crate::html::{esc, split};
use crate::ui::Interface;

/// What the linker saw: the `(entry id, language)` pairs it linked and the `(marker id, language)` pairs that named
/// no entry.
#[derive(Debug, Default)]
pub(crate) struct Report {
    pub(crate) used: BTreeSet<(String, String)>,
    pub(crate) unknown: BTreeSet<(String, String)>,
}

/// The HTML id of an entry in a language: each language has its own list, so each has its own ids.
fn entry_id(lang: &str, id: &str) -> String {
    format!("g-{}-{}", esc(lang), esc(id))
}

/// The interface text `key` in `lang` only.
fn word(ui: &Interface, langs: &[Language], key: &str, lang: &str) -> String {
    let one: Vec<Language> = langs.iter().filter(|l| l.code == lang).cloned().collect();
    ui.text(key, None, &one).get(lang).cloned().unwrap_or_default()
}

/// The first letter of `name`, upper-cased, as the A-Z strip shows it; `#` for a name that starts with no letter.
fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .and_then(|c| c.to_uppercase().next())
        .map_or_else(|| "#".to_owned(), String::from)
}

/// The `glossary` block: for each language a box with the A-Z strip and the entries in that language's order.
pub(crate) fn block(input: &Input, terms: &[Term]) -> Result<String, RenderError> {
    let langs = &input.spec.languages;
    let ui = Interface::builtin()?;
    let lists = split(langs, |lang| list(&ui, langs, terms, lang));
    Ok(format!(r#"<div class="glossary" data-glossary>{lists}</div>"#))
}

fn list(ui: &Interface, langs: &[Language], terms: &[Term], lang: &str) -> String {
    fn name<'t>(t: &'t Term, lang: &str) -> &'t str {
        t.name.get(lang).map_or("", String::as_str)
    }
    let mut order: Vec<&Term> = terms.iter().collect();
    order.sort_by_cached_key(|t| (name(t, lang).to_lowercase(), t.id.clone()));
    let mut strip = String::new();
    let mut last = String::new();
    let mut items = String::new();
    for t in &order {
        let letter = initial(name(t, lang));
        if letter != last {
            if !strip.is_empty() {
                strip.push(' ');
            }
            let _ = write!(strip, r##"<a href="#{}">{}</a>"##, entry_id(lang, &t.id), esc(&letter));
            last = letter;
        }
        let _ = write!(
            items,
            r#"<li class="card" id="{}"><p class="feature"><b>{}</b></p><p>{}</p>"#,
            entry_id(lang, &t.id),
            esc(name(t, lang)),
            t.def.get(lang).map_or_else(String::new, |d| esc(d)),
        );
        let see: Vec<String> = t
            .see
            .iter()
            .filter_map(|id| terms.iter().find(|o| &o.id == id))
            .map(|o| format!(r##"<a href="#{}">{}</a>"##, entry_id(lang, &o.id), esc(name(o, lang))))
            .collect();
        if !see.is_empty() {
            let _ = write!(
                items,
                r#"<p class="meta"><b>{}</b>: {}</p>"#,
                esc(&word(ui, langs, "see-also", lang)),
                see.join(", ")
            );
        }
        items.push_str("</li>");
    }
    format!(
        r#"<div data-filter><nav class="az" aria-label="{}">{strip}</nav><ul class="cards features gloss">{items}</ul></div>"#,
        esc(&word(ui, langs, "glossary-az", lang)),
    )
}

/// Where a text node is: what the linker may do in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Plain text: terms and markers link on first use.
    Normal,
    /// Heading, link, fragment, ...: markers show as plain words, nothing links.
    Skip,
    /// Code: the text stays as written, `[[...]]` included.
    Literal,
    /// The glossary itself: markers link, patterns do not.
    Glossary,
}

/// An open element.
struct Frame {
    name: String,
    lang: Option<String>,
    mode: Mode,
}

/// Elements whose text never links.
const SKIP: [&str; 20] = [
    "h1", "h2", "h3", "h4", "h5", "h6", "a", "code", "pre", "kbd", "samp", "var", "button", "svg", "label", "select",
    "option", "textarea", "nav", "summary",
];

/// Of those, the elements that hold code: markers are not read there.
const LITERAL: [&str; 4] = ["code", "pre", "kbd", "samp"];

/// Elements with no end tag.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr",
];

/// A `[[id]]` or `[[id|shown]]` in a text.
struct Marker<'a> {
    start: usize,
    end: usize,
    id: &'a str,
    shown: Option<&'a str>,
}

/// The first marker in `s` whose id has the form of an entry id.
fn next_marker(s: &str) -> Option<Marker<'_>> {
    let mut from = 0;
    while let Some(off) = s.get(from..).and_then(|r| r.find("[[")) {
        let start = from + off;
        let inner_start = start + 2;
        let close = s.get(inner_start..).and_then(|r| r.find("]]"))?;
        let end = inner_start + close;
        let inner = s.get(inner_start..end).unwrap_or_default();
        let (id, shown) = match inner.split_once('|') {
            Some((id, shown)) => (id.trim(), Some(shown.trim()).filter(|t| !t.is_empty())),
            None => (inner.trim(), None),
        };
        if is_term_id(id) && !inner.contains('[') {
            return Some(Marker {
                start,
                end: end + 2,
                id,
                shown,
            });
        }
        from = inner_start;
    }
    None
}

/// `s` with every marker replaced by its shown words, else by the entry's term in `lang`.
fn without_markers(s: &str, lang: &str, terms: &[Term]) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(m) = next_marker(rest) {
        out.push_str(rest.get(..m.start).unwrap_or_default());
        let shown = m.shown.map(str::to_owned).or_else(|| {
            terms
                .iter()
                .find(|t| t.id == m.id)
                .and_then(|t| t.name.get(lang).cloned())
        });
        out.push_str(shown.as_deref().unwrap_or(m.id));
        rest = rest.get(m.end..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

/// Case folding for matching: the first lower-case char.
fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// A pattern in a text node: byte range and the entry it belongs to.
struct Hit {
    start: usize,
    end: usize,
    term: usize,
}

/// How a pattern stands in the page: escaped by folio, and with its quotes left literal as in rendered Markdown.
fn written_forms(pattern: &str) -> Vec<String> {
    let escaped = esc(pattern.trim());
    let literal = escaped.replace("&#x27;", "'").replace("&quot;", "\"");
    if literal == escaped {
        vec![escaped]
    } else {
        vec![escaped, literal]
    }
}

/// The linker of one page.
pub(crate) struct Linker<'a> {
    terms: &'a [Term],
    by_id: BTreeMap<&'a str, usize>,
    /// Per language: each entry's patterns, HTML-escaped and case-folded.
    patterns: BTreeMap<String, Vec<(usize, Vec<char>)>>,
}

impl<'a> Linker<'a> {
    pub(crate) fn new(terms: &'a [Term], langs: &[Language]) -> Self {
        let by_id = terms.iter().enumerate().map(|(k, t)| (t.id.as_str(), k)).collect();
        let patterns = langs
            .iter()
            .map(|l| {
                let list = terms
                    .iter()
                    .enumerate()
                    .flat_map(|(k, t)| {
                        t.patterns(&l.code)
                            .into_iter()
                            .flat_map(written_forms)
                            .map(move |p| (k, p.chars().map(fold).collect::<Vec<char>>()))
                    })
                    .collect();
                (l.code.clone(), list)
            })
            .collect();
        Self { terms, by_id, patterns }
    }

    /// True when linking can change something: the page has entries, or `html` has a marker.
    pub(crate) fn applies(&self, html: &str) -> bool {
        !self.terms.is_empty() || html.contains("[[")
    }

    /// `html` with the first use of each term linked, and the markers resolved.
    pub(crate) fn link(&self, html: &str, report: &mut Report) -> String {
        let mut out = String::with_capacity(html.len() + html.len() / 16);
        let mut stack: Vec<Frame> = Vec::new();
        let mut seen: BTreeSet<(usize, String)> = BTreeSet::new();
        let mut i = 0;
        while i < html.len() {
            let rest = html.get(i..).unwrap_or_default();
            let Some(off) = rest.find('<') else {
                self.text(rest, stack.last(), &mut seen, report, &mut out);
                break;
            };
            self.text(
                rest.get(..off).unwrap_or_default(),
                stack.last(),
                &mut seen,
                report,
                &mut out,
            );
            let p = i + off;
            let at = html.get(p..).unwrap_or_default();
            i = if at.starts_with("<!--") {
                let end = at.find("-->").map_or(html.len(), |e| p + e + 3);
                out.push_str(html.get(p..end).unwrap_or_default());
                end
            } else if at.starts_with("</") {
                let end = tag_end(html, p);
                let name: String = at
                    .get(2..)
                    .unwrap_or_default()
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect::<String>()
                    .to_ascii_lowercase();
                if let Some(pos) = stack.iter().rposition(|f| f.name == name) {
                    stack.truncate(pos);
                }
                out.push_str(html.get(p..end).unwrap_or_default());
                end
            } else if at.chars().nth(1).is_some_and(|c| c.is_ascii_alphabetic()) {
                Self::start_tag(html, p, &mut stack, &mut seen, &mut out)
            } else {
                out.push('<');
                p + 1
            };
        }
        out
    }

    /// Handle the start tag at `p`; returns where the scan goes on.
    fn start_tag(
        html: &str,
        p: usize,
        stack: &mut Vec<Frame>,
        seen: &mut BTreeSet<(usize, String)>,
        out: &mut String,
    ) -> usize {
        let end = tag_end(html, p);
        let raw = html.get(p..end).unwrap_or_default();
        let Some(tag) = start_tags(raw).into_iter().next() else {
            out.push_str(raw);
            return end;
        };
        let name = tag.name.as_str();
        out.push_str(raw);
        if raw.ends_with("/>") || VOID.contains(&name) {
            return end;
        }
        if name == "script" || name == "style" {
            // not markup inside: copy up to the end tag
            let close = format!("</{name}");
            let lower = html.get(end..).unwrap_or_default().to_ascii_lowercase();
            let stop = lower.find(&close).map_or(html.len(), |e| end + e);
            let stop = tag_end(html, stop).max(stop);
            out.push_str(html.get(end..stop).unwrap_or_default());
            return stop;
        }
        if name == "h2" || name == "h3" {
            seen.clear();
        }
        let parent = stack.last();
        let parent_mode = parent.map_or(Mode::Normal, |f| f.mode);
        let mode = if parent_mode == Mode::Literal || LITERAL.contains(&name) {
            Mode::Literal
        } else if parent_mode == Mode::Skip || SKIP.contains(&name)
            // a chart's texts also label its drawing and its data: no links inside
            || tag.attr("data-fragment").is_some()
            || tag.attr("data-chart").is_some()
            // a checker's rule texts are its own words
            || tag.attr("data-rules").is_some()
        {
            Mode::Skip
        } else if tag.attr("data-glossary").is_some() {
            Mode::Glossary
        } else {
            parent_mode
        };
        let lang = tag
            .attr("lang")
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .or_else(|| parent.and_then(|f| f.lang.clone()));
        stack.push(Frame {
            name: tag.name.clone(),
            lang,
            mode,
        });
        end
    }

    /// Write the text node `s` to `out`, linked as its frame allows.
    fn text(
        &self,
        s: &str,
        frame: Option<&Frame>,
        seen: &mut BTreeSet<(usize, String)>,
        report: &mut Report,
        out: &mut String,
    ) {
        let Some((lang, mode)) = frame.and_then(|f| f.lang.as_deref().map(|l| (l, f.mode))) else {
            out.push_str(s);
            return;
        };
        if mode == Mode::Literal {
            out.push_str(s);
            return;
        }
        let mut rest = s;
        loop {
            let marker = next_marker(rest);
            let hit = (mode == Mode::Normal)
                .then(|| self.next_pattern(rest, lang, seen))
                .flatten();
            match (marker, hit) {
                (Some(m), h) if h.as_ref().is_none_or(|h| m.start <= h.start) => {
                    out.push_str(rest.get(..m.start).unwrap_or_default());
                    self.marker(&m, rest, lang, mode, seen, report, out);
                    rest = rest.get(m.end..).unwrap_or_default();
                }
                (_, Some(h)) => {
                    out.push_str(rest.get(..h.start).unwrap_or_default());
                    seen.insert((h.term, lang.to_owned()));
                    report.used.insert((self.id_of(h.term), lang.to_owned()));
                    out.push_str(&self.anchor(h.term, lang, rest.get(h.start..h.end).unwrap_or_default()));
                    rest = rest.get(h.end..).unwrap_or_default();
                }
                (_, None) => break,
            }
        }
        out.push_str(rest);
    }

    fn id_of(&self, term: usize) -> String {
        self.terms.get(term).map_or_else(String::new, |t| t.id.clone())
    }

    /// Write one marker.
    #[expect(clippy::too_many_arguments, reason = "the linker's state, passed down from `text`")]
    fn marker(
        &self,
        m: &Marker<'_>,
        rest: &str,
        lang: &str,
        mode: Mode,
        seen: &mut BTreeSet<(usize, String)>,
        report: &mut Report,
        out: &mut String,
    ) {
        let Some(&k) = self.by_id.get(m.id) else {
            report.unknown.insert((m.id.to_owned(), lang.to_owned()));
            out.push_str(rest.get(m.start..m.end).unwrap_or_default());
            return;
        };
        let shown = m.shown.map_or_else(
            || {
                self.terms
                    .get(k)
                    .and_then(|t| t.name.get(lang))
                    .map_or_else(|| esc(m.id), |t| esc(t))
            },
            str::to_owned,
        );
        let link = match mode {
            Mode::Normal => {
                report.used.insert((m.id.to_owned(), lang.to_owned()));
                seen.insert((k, lang.to_owned()))
            }
            // `text` returns before any marker in code is read
            Mode::Skip | Mode::Literal => {
                report.used.insert((m.id.to_owned(), lang.to_owned()));
                false
            }
            Mode::Glossary => true,
        };
        if link {
            out.push_str(&self.anchor(k, lang, &shown));
        } else {
            out.push_str(&shown);
        }
    }

    /// The link to entry `k` around `shown` (HTML), with the definition as its accessible description.
    fn anchor(&self, k: usize, lang: &str, shown: &str) -> String {
        let Some(t) = self.terms.get(k) else {
            return shown.to_owned();
        };
        let def = t
            .def
            .get(lang)
            .map_or_else(String::new, |d| esc(&without_markers(d, lang, self.terms)));
        format!(
            r##"<a class="gl" href="#{}" title="{def}">{shown}</a>"##,
            entry_id(lang, &t.id)
        )
    }

    /// The first pattern match in `s` of an entry not yet linked in this section: the earliest, then the longest.
    fn next_pattern(&self, s: &str, lang: &str, seen: &BTreeSet<(usize, String)>) -> Option<Hit> {
        let pats = self.patterns.get(lang)?;
        let chars: Vec<(usize, char)> = s.char_indices().collect();
        let mut best: Option<Hit> = None;
        for (k, pat) in pats {
            if pat.is_empty() || seen.contains(&(*k, lang.to_owned())) {
                continue;
            }
            let Some(at) = (0..chars.len()).find(|&at| matches_at(&chars, at, pat)) else {
                continue;
            };
            let start = chars.get(at).map_or(0, |c| c.0);
            let end = chars.get(at + pat.len()).map_or(s.len(), |c| c.0);
            let better = best
                .as_ref()
                .is_none_or(|b| start < b.start || (start == b.start && end > b.end));
            if better {
                best = Some(Hit { start, end, term: *k });
            }
        }
        best
    }
}

/// Is a whole-word match of `pat` (case-folded) at char index `at` of `chars`?
fn matches_at(chars: &[(usize, char)], at: usize, pat: &[char]) -> bool {
    let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
    if at > 0
        && chars
            .get(at - 1)
            .is_some_and(|(_, c)| word(*c) || matches!(c, '&' | '#'))
    {
        return false;
    }
    let same = pat
        .iter()
        .enumerate()
        .all(|(j, p)| chars.get(at + j).is_some_and(|(_, c)| fold(*c) == *p));
    if !same {
        return false;
    }
    // an entity after the match (`gate&#x27;s`) ends the word
    !chars.get(at + pat.len()).is_some_and(|(_, c)| word(*c))
}

/// The byte offset just after the `>` that ends the tag starting at `p` (quotes respected), or the end of `html`.
fn tag_end(html: &str, p: usize) -> usize {
    let mut quote: Option<u8> = None;
    for (k, b) in html.as_bytes().iter().enumerate().skip(p + 1) {
        match (quote, *b) {
            (Some(q), c) if c == q => quote = None,
            (None, b'"' | b'\'') => quote = Some(*b),
            (None, b'>') => return k + 1,
            (Some(_) | None, _) => {}
        }
    }
    html.len()
}

#[cfg(test)]
mod tests {
    use folio_core::{LangStatus, Matches, Text};

    use super::*;

    fn lang(code: &str) -> Language {
        Language {
            code: code.to_owned(),
            label: code.to_owned(),
            name: code.to_owned(),
            status: LangStatus::Required,
        }
    }

    fn term(id: &str, en: &str, uk: &str, extra: &[&str]) -> Term {
        Term {
            id: id.to_owned(),
            name: Text::from([("en".to_owned(), en.to_owned()), ("uk".to_owned(), uk.to_owned())]),
            def: Text::from([
                ("en".to_owned(), format!("{en} means [[other]].")),
                ("uk".to_owned(), format!("{uk} означає.")),
            ]),
            matches: Matches::All(extra.iter().map(|s| (*s).to_owned()).collect()),
            see: Vec::new(),
        }
    }

    fn run(html: &str) -> (String, Report) {
        let terms = [
            term("gate", "Gate", "Шлюз", &["gates"]),
            term("other", "Other", "Інше", &[]),
        ];
        let linker = Linker::new(&terms, &[lang("en"), lang("uk")]);
        let mut report = Report::default();
        (linker.link(html, &mut report), report)
    }

    const LINK_EN: &str = r##"<a class="gl" href="#g-en-gate" title="Gate means Other.">"##;

    #[test]
    fn only_the_first_use_per_section_and_language_links() {
        let (out, report) = run(
            r#"<div data-l="en" lang="en"><p>The gate, then gates.</p><h3>A gate</h3><p>Gates again.</p></div><div data-l="uk" lang="uk"><p>Шлюз і шлюз.</p></div>"#,
        );
        assert_eq!(out.matches(LINK_EN).count(), 2, "{out}");
        assert!(out.contains(&format!("The {LINK_EN}gate</a>, then gates.")), "{out}");
        assert!(out.contains(r##"<a class="gl" href="#g-uk-gate""##));
        assert_eq!(out.matches("class=\"gl\"").count(), 3, "{out}");
        assert!(report.used.contains(&("gate".to_owned(), "uk".to_owned())));
    }

    #[test]
    fn nothing_links_in_headings_links_code_or_fragments() {
        let (out, report) = run(
            r##"<div lang="en"><h3>The gate</h3><p><a href="#x">gate</a> <code>gate</code></p><div class="fragment" data-fragment="f"><p>gate</p></div><nav><a href="#y">gate</a></nav></div>"##,
        );
        assert!(!out.contains("class=\"gl\""), "{out}");
        assert!(report.used.is_empty());
    }

    #[test]
    fn whole_words_only_and_entities_are_left_alone() {
        let (out, _) = run(r#"<p lang="en">Gatekeeper, agate, gate-way and R&amp;D but the Gate&#x27;s own.</p>"#);
        assert_eq!(out.matches("class=\"gl\"").count(), 1, "{out}");
        assert!(out.contains(">Gate</a>&#x27;s"), "{out}");
    }

    #[test]
    fn a_marker_links_once_then_shows_plain_and_an_unknown_one_is_reported() {
        let (out, report) = run(r#"<p lang="en">See [[gate]] and [[gate|the gates]], also [[nope]].</p>"#);
        assert!(
            out.contains(&format!("See {LINK_EN}Gate</a> and the gates, also [[nope]].")),
            "{out}"
        );
        assert_eq!(report.unknown, BTreeSet::from([("nope".to_owned(), "en".to_owned())]));
    }

    #[test]
    fn markers_in_a_heading_show_plain_but_count_as_use() {
        let (out, report) = run(r#"<h3 lang="en">About [[gate]]</h3>"#);
        assert_eq!(out, r#"<h3 lang="en">About Gate</h3>"#);
        assert!(report.used.contains(&("gate".to_owned(), "en".to_owned())));
    }

    #[test]
    fn the_glossary_resolves_markers_and_patterns_stay_off() {
        let (out, report) =
            run(r#"<div data-glossary><div lang="en"><ul><li>Gate; [[other]] and gate</li></ul></div></div>"#);
        assert!(out.contains(r##"<a class="gl" href="#g-en-other""##), "{out}");
        assert_eq!(out.matches("class=\"gl\"").count(), 1, "{out}");
        assert!(report.used.is_empty());
    }

    #[test]
    fn text_without_a_language_and_script_are_untouched() {
        let html = r"<p>gate</p><script>if (a<b) {gate}</script>";
        let (out, _) = run(html);
        assert_eq!(out, html);
    }

    #[test]
    fn a_term_with_an_apostrophe_links_in_markdown_and_in_escaped_text() {
        let terms = [term("o", "O'Auth", "Об'єкт", &[])];
        let linker = Linker::new(&terms, &[lang("en"), lang("uk")]);
        for html in [
            r#"<p lang="en">Use O'Auth.</p>"#,
            r#"<p lang="en">Use O&#x27;Auth.</p>"#,
            r#"<p lang="uk">Це об'єкт.</p>"#,
        ] {
            let out = linker.link(html, &mut Report::default());
            assert_eq!(out.matches("class=\"gl\"").count(), 1, "{out}");
        }
    }

    #[test]
    fn the_earliest_then_longest_pattern_wins() {
        let terms = [term("a", "Gate", "Шлюз", &[]), term("b", "Gate keeper", "Х", &[])];
        let linker = Linker::new(&terms, &[lang("en")]);
        let mut report = Report::default();
        let out = linker.link(r#"<p lang="en">The gate keeper.</p>"#, &mut report);
        assert!(out.contains(">gate keeper</a>"), "{out}");
        assert_eq!(out.matches("class=\"gl\"").count(), 1);
    }

    #[test]
    fn markers_in_code_stay_as_written() {
        let terms = [term("bin", "Binary", "Двійковий", &[])];
        let linker = Linker::new(&terms, &[lang("en")]);
        let mut report = Report::default();
        let html = r#"<div lang="en"><pre><code>[[bin]] [[nope]]</code></pre><h2><kbd>[[bin]]</kbd></h2></div>"#;
        assert_eq!(linker.link(html, &mut report), html);
        assert!(report.unknown.is_empty() && report.used.is_empty());
    }
}
