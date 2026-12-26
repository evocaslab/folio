//! The reader view of a page: its headings, text and links in reading order, per language, and a small baseline of it.
//!
//! A refactor of markup or style must not change what a reader reads. [`reader_view`] reduces an HTML page to lines
//! (`# Heading`, text, `text <href>` for a link), grouped by the language of the nearest `lang` attribute below the
//! root; [`Baseline`] keeps a SHA-256 and a length per language, and [`compare`] says which languages changed and
//! shows the changed lines. Pure: the caller reads and writes the files.
//!
//! API facts (html5ever 0.40): `parse_document(..).one(html)` never fails; `RcDom::document` holds the root element
//! among its children; `Node::children` is in document order. Adjacent inline text joins with no added space, as a
//! reader sees it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use html5ever::tendril::TendrilSink as _;
use html5ever::{ParseOpts, parse_document};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The key of text outside any language section.
pub const COMMON: &str = "-";

/// The `schema_version` of a [`Baseline`] file.
pub const BASELINE_VERSION: u32 = 1;

/// Elements whose content is not reading text.
const SKIPPED: [&str; 8] = [
    "script", "style", "template", "noscript", "svg", "head", "button", "nav",
];

/// Elements that end a line before and after their content.
const BLOCKS: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "body",
    "br",
    "dd",
    "details",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "li",
    "main",
    "ol",
    "p",
    "pre",
    "section",
    "summary",
    "table",
    "tbody",
    "td",
    "th",
    "thead",
    "tr",
    "ul",
];

/// The reading lines per language code ([`COMMON`] for text outside any language section), each in reading order.
pub type ReaderView = BTreeMap<String, Vec<String>>;

/// Reduces `html` to its reader view.
#[must_use]
pub fn reader_view(html: &str) -> ReaderView {
    let doc = parse_document(RcDom::default(), ParseOpts::default()).one(html);
    let mut walk = Walk::default();
    // the only element child of the document is `<html>`
    for node in doc.document.children.borrow().iter() {
        walk.element(node);
    }
    walk.flush();
    walk.view
}

#[derive(Default)]
struct Walk {
    view: ReaderView,
    buffer: String,
    lang: String,
    heading: Option<usize>,
    /// The address of the link being read.
    href: Option<String>,
    /// Where that link's own text starts in `buffer`.
    link_start: usize,
}

impl Walk {
    /// Writes the address after the text the open link has put on this line, when it has put any.
    fn mark_link(&mut self) {
        if let Some(href) = &self.href
            && self.buffer.get(self.link_start..).is_some_and(|s| !s.trim().is_empty())
        {
            let _ = write!(self.buffer, " <{href}>");
        }
    }

    /// Ends the current line under the language it was read in.
    fn flush(&mut self) {
        self.mark_link();
        let text = self.buffer.split_whitespace().collect::<Vec<_>>().join(" ");
        self.buffer.clear();
        self.link_start = 0;
        if text.is_empty() {
            return;
        }
        let line = match self.heading {
            Some(level) => format!("{} {text}", "#".repeat(level)),
            None => text,
        };
        let lang = if self.lang.is_empty() { COMMON } else { &self.lang };
        self.view.entry(lang.to_owned()).or_default().push(line);
    }

    fn element(&mut self, root: &Handle) {
        enum Step {
            Visit(Handle),
            Close {
                boundary: bool,
                lang: Option<String>,
                heading: Option<usize>,
                link: bool,
            },
        }

        let mut stack = vec![Step::Visit(std::rc::Rc::clone(root))];
        while let Some(step) = stack.pop() {
            let node = match step {
                Step::Visit(node) => node,
                Step::Close {
                    boundary,
                    lang,
                    heading,
                    link,
                } => {
                    if link {
                        self.mark_link();
                        self.href = None;
                    }
                    if boundary {
                        self.flush();
                    }
                    if let Some(outer) = lang {
                        self.lang = outer;
                    }
                    self.heading = heading;
                    continue;
                }
            };
            let NodeData::Element { name, attrs, .. } = &node.data else {
                if let NodeData::Text { contents } = &node.data {
                    self.buffer.push_str(&contents.borrow());
                }
                continue;
            };
            let name: &str = &name.local;
            if SKIPPED.contains(&name) {
                continue;
            }
            let attrs = attrs.borrow();
            let attr = |key: &str| {
                attrs
                    .iter()
                    .find(|a| &*a.name.local == key)
                    .map(|a| a.value.to_string())
            };
            // The root language is the page default, not a section.
            let own = if std::rc::Rc::ptr_eq(&node, root) {
                None
            } else {
                attr("lang")
            };
            let boundary = BLOCKS.contains(&name) || own.is_some();
            if boundary {
                self.flush();
            }
            let href = if name == "a" { attr("href") } else { None };
            stack.push(Step::Close {
                boundary,
                lang: own.map(|lang| std::mem::replace(&mut self.lang, lang)),
                heading: self.heading,
                link: href.is_some(),
            });
            if href.is_some() {
                self.href = href;
                self.link_start = self.buffer.len();
            }
            if let Some(level) = name
                .strip_prefix('h')
                .and_then(|n| n.parse::<usize>().ok())
                .filter(|n| (1..=6).contains(n))
            {
                self.heading = Some(level);
            }
            stack.extend(node.children.borrow().iter().rev().cloned().map(Step::Visit));
        }
    }
}

/// What the baseline keeps for one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LangBaseline {
    /// SHA-256 of the language's lines joined with `\n`, lower-case hex.
    pub sha256: String,
    /// Length of those joined lines in bytes.
    pub length: usize,
}

/// A small baseline file: the hash and length of every language's reading text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Baseline {
    /// Always [`BASELINE_VERSION`].
    pub schema_version: u32,
    /// Per language code.
    pub languages: BTreeMap<String, LangBaseline>,
}

fn joined(lines: &[String]) -> String {
    lines.join("\n")
}

fn hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

impl Baseline {
    /// The baseline of `view`.
    #[must_use]
    pub fn of(view: &ReaderView) -> Self {
        let languages = view
            .iter()
            .map(|(lang, lines)| {
                let text = joined(lines);
                (
                    lang.clone(),
                    LangBaseline {
                        sha256: hex(&text),
                        length: text.len(),
                    },
                )
            })
            .collect();
        Self {
            schema_version: BASELINE_VERSION,
            languages,
        }
    }
}

/// The view as the text file kept next to a baseline (used to show a diff): `[lang]` then its lines.
#[must_use]
pub fn render_view(view: &ReaderView) -> String {
    let mut out = String::new();
    for (lang, lines) in view {
        let _ = writeln!(out, "[{lang}]");
        for line in lines {
            // a text line such as `[dependencies]` must not read back as a language header
            let escape = if line.starts_with(['[', '\\']) { "\\" } else { "" };
            let _ = writeln!(out, "{escape}{line}");
        }
    }
    out
}

/// Parses [`render_view`] output back.
#[must_use]
pub fn parse_view(text: &str) -> ReaderView {
    let mut view = ReaderView::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if let Some(lang) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            view.entry(lang.to_owned()).or_default();
            current = Some(lang.to_owned());
        } else if let Some(lang) = &current {
            let line = line.strip_prefix('\\').unwrap_or(line);
            view.entry(lang.clone()).or_default().push(line.to_owned());
        }
    }
    view
}

/// Compares `view` with `baseline`; one line per difference, empty when the reading text is the same. With `old`
/// (the view kept at baseline time) a changed language lists its removed (`-`) and added (`+`) lines.
#[must_use]
pub fn compare(baseline: &Baseline, view: &ReaderView, old: Option<&ReaderView>) -> Vec<String> {
    let now = Baseline::of(view);
    let mut out = Vec::new();
    let langs: std::collections::BTreeSet<&String> = baseline.languages.keys().chain(now.languages.keys()).collect();
    for lang in langs {
        match (baseline.languages.get(lang), now.languages.get(lang)) {
            (Some(was), Some(is)) if was == is => {}
            (Some(was), Some(is)) => {
                out.push(format!(
                    "reader [{lang}]: changed (length {} -> {}, sha256 {} -> {})",
                    was.length,
                    is.length,
                    short(&was.sha256),
                    short(&is.sha256)
                ));
                match old.and_then(|o| o.get(lang)) {
                    Some(before) => out.extend(line_diff(before, view.get(lang).map_or(&[][..], Vec::as_slice))),
                    None => out.push("  (no saved lines to show the diff; write the baseline again)".to_owned()),
                }
            }
            (Some(_), None) => out.push(format!("reader [{lang}]: missing from the page")),
            (None, Some(_)) => out.push(format!("reader [{lang}]: new, not in the baseline")),
            (None, None) => {}
        }
    }
    out
}

fn short(hash: &str) -> &str {
    hash.get(..12).unwrap_or(hash)
}

/// Removed and added lines, using a shortest edit when the LCS table fits.
fn line_diff(old: &[String], new: &[String]) -> Vec<String> {
    let (old_len, new_len) = (old.len(), new.len());
    // Bound the LCS table including its sentinel row and column. For larger inputs
    // keep the common ends and show the changed middle as one replacement.
    if (old_len + 1).saturating_mul(new_len + 1) > 1_000_000 {
        let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        let (old, new) = (&old[prefix..], &new[prefix..]);
        let suffix = old
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        return old[..old.len() - suffix]
            .iter()
            .map(|line| format!("  - {line}"))
            .chain(new[..new.len() - suffix].iter().map(|line| format!("  + {line}")))
            .collect();
    }
    // common[x][y]: length of the longest common subsequence of old[x..] and new[y..]
    let mut common = vec![vec![0_usize; new_len + 1]; old_len + 1];
    for x in (0..old_len).rev() {
        for y in (0..new_len).rev() {
            common[x][y] = if old[x] == new[y] {
                common[x + 1][y + 1] + 1
            } else {
                common[x + 1][y].max(common[x][y + 1])
            };
        }
    }
    let mut out = Vec::new();
    let (mut x, mut y) = (0, 0);
    while x < old_len || y < new_len {
        let same = matches!((old.get(x), new.get(y)), (Some(l), Some(r)) if l == r);
        if same {
            x += 1;
            y += 1;
        } else if y >= new_len || (x < old_len && common[x + 1][y] >= common[x][y + 1]) {
            out.push(format!("  - {}", old[x]));
            x += 1;
        } else {
            out.push(format!("  + {}", new[y]));
            y += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<!doctype html><html lang="en"><head><title>T</title><style>p{color:red}</style></head>
<body><nav><a href="#x">Tab</a></nav><h1>Title</h1>
<div data-l="en" lang="en"><h2>Gate</h2><p>Read the <a href="https://example.org/a">guide</a> first.</p></div>
<div data-l="uk" lang="uk"><p>Спочатку прочитайте.</p></div><script>var x = 1;</script></body></html>"##;

    #[test]
    fn deep_inline_text_remains_visible() {
        let html = format!("{}inside{} after", "<span>".repeat(4096), "</span>".repeat(4096));
        assert_eq!(reader_view(&html)[COMMON], ["inside after"]);
    }

    #[test]
    fn large_diff_replaces_the_changed_middle_in_linear_space() {
        let mut old = vec!["same".to_owned(); 1100];
        let mut new = old.clone();
        old[500] = "old".into();
        new[500] = "new".into();
        old[502] = "before".into();
        new[502] = "after".into();
        assert_eq!(
            line_diff(&old, &new),
            ["  - old", "  - same", "  - before", "  + new", "  + same", "  + after"]
        );
    }

    #[test]
    fn groups_lines_by_language_in_reading_order() {
        let view = reader_view(PAGE);
        assert_eq!(view[COMMON], vec!["# Title"]);
        assert_eq!(
            view["en"],
            vec!["## Gate", "Read the guide <https://example.org/a> first."]
        );
        assert_eq!(view["uk"], vec!["Спочатку прочитайте."]);
    }

    #[test]
    fn inline_text_joins_as_read_and_blocks_stay_apart() {
        let view = reader_view("<p>un<b>believ</b>able <i>but</i> true</p><p>one</p><p>two<br>three</p>");
        assert_eq!(view[COMMON], vec!["unbelievable but true", "one", "two", "three"]);
    }

    #[test]
    fn text_after_a_section_in_another_language_keeps_its_own() {
        let view = reader_view(r#"<div lang="en">before<span lang="uk">Привіт</span>after</div>"#);
        // the first `lang` is below the root `<html>`, so it is a section
        assert_eq!(view["en"], vec!["before", "after"]);
        assert_eq!(view["uk"], vec!["Привіт"]);
    }

    #[test]
    fn a_link_keeps_its_address_with_its_own_text_only() {
        let view = reader_view(r##"<p><a href="#m"><span lang="en">Skip</span><span lang="uk">Далі</span></a></p>"##);
        assert_eq!(view["en"], vec!["Skip <#m>"]);
        assert_eq!(view["uk"], vec!["Далі <#m>"]);
        // an icon-only link gives its address to no other text
        let view = reader_view(r##"<h3>Title <a href="#t"><svg></svg></a></h3>"##);
        assert_eq!(view[COMMON], vec!["### Title"]);
    }

    #[test]
    fn view_text_round_trips() {
        let view = reader_view(PAGE);
        assert_eq!(parse_view(&render_view(&view)), view);
    }

    #[test]
    fn diff_lists_removed_and_added_lines() {
        let a = vec!["one".to_owned(), "two".to_owned()];
        let b = vec!["one".to_owned(), "three".to_owned()];
        assert_eq!(line_diff(&a, &b), vec!["  - two", "  + three"]);
    }

    #[test]
    fn view_text_keeps_lines_in_brackets() {
        let lines = ["Intro", "[dependencies]", "\\[x]", "[[bin]]"]
            .map(str::to_owned)
            .to_vec();
        let view = ReaderView::from([("en".to_owned(), lines)]);
        assert_eq!(parse_view(&render_view(&view)), view);
    }
}
