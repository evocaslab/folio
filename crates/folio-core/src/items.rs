//! The rules of `folio check` over decision (`D-<n>`) and question (`Q-<n>`) items: ids have the form and are
//! unique on the page, `supersedes` and `blocks` name existing items, an answered question has its answer, and every
//! `D-<n>` / `Q-<n>` written in an item text or a Markdown source names an item.
//!
//! Pure, like [`crate::rules`]: the caller passes the spec and the source texts.

use std::collections::BTreeMap;

use crate::check::Finding;
use crate::model::{Block, Decision, DecisionStatus, Question, QuestionStatus, Spec, Text};

/// An item id is not `D-<n>` (decision) or `Q-<n>` (question), `n` from 1 without leading zeros.
pub const ITEM_ID_FORM: &str = "item-id-form";
/// Two items share an id.
pub const ITEM_ID_DUPLICATE: &str = "item-id-duplicate";
/// `supersedes` or `blocks` names no item, or a superseded decision is named by no later one.
pub const ITEM_REF_UNRESOLVED: &str = "item-ref-unresolved";
/// An answered question has no answer, or a question that is not answered has one.
pub const QUESTION_ANSWER: &str = "question-answer";
/// A `D-<n>` or `Q-<n>` in an item text or a Markdown source names no item of the page.
pub const TEXT_REF_UNRESOLVED: &str = "text-ref-unresolved";

/// True when `id` is `<prefix>-<n>` with `n` a positive number without leading zeros.
#[must_use]
pub fn is_item_id(id: &str, prefix: char) -> bool {
    let Some(n) = id.strip_prefix(prefix).and_then(|r| r.strip_prefix('-')) else {
        return false;
    };
    n.starts_with(|c: char| ('1'..='9').contains(&c)) && n.bytes().all(|b| b.is_ascii_digit())
}

/// The item references in `text`: each `D-<digits>` or `Q-<digits>` that stands as a word of its own (not inside a
/// longer word such as `ABC-D-1` or `Q-1x`), with its byte offset.
#[must_use]
pub fn item_refs(text: &str) -> Vec<(usize, &str)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    for (p, c) in text.char_indices() {
        if c != 'D' && c != 'Q' {
            continue;
        }
        let before = text.get(..p).and_then(|s| s.chars().next_back());
        if before.is_some_and(|b| b.is_alphanumeric() || b == '_' || b == '-') {
            continue;
        }
        if bytes.get(p + 1) != Some(&b'-') {
            continue;
        }
        let digits = bytes
            .get(p + 2..)
            .unwrap_or_default()
            .iter()
            .take_while(|d| d.is_ascii_digit())
            .count();
        if digits == 0 {
            continue;
        }
        let end = p + 2 + digits;
        let after = text.get(end..).and_then(|s| s.chars().next());
        if after.is_some_and(|a| a.is_alphanumeric() || a == '_') {
            continue;
        }
        if let Some(token) = text.get(p..end) {
            out.push((p, token));
        }
    }
    out
}

/// One item of the spec with its dotted path.
enum Entry<'a> {
    Decision(&'a Decision, String),
    Question(&'a Question, String),
}

impl Entry<'_> {
    fn id(&self) -> &str {
        match self {
            Self::Decision(d, _) => &d.id,
            Self::Question(q, _) => &q.id,
        }
    }

    fn at(&self) -> &str {
        match self {
            Self::Decision(_, at) | Self::Question(_, at) => at,
        }
    }

    const fn prefix(&self) -> char {
        match self {
            Self::Decision(..) => 'D',
            Self::Question(..) => 'Q',
        }
    }

    /// The texts of the item with the field name each is found under.
    fn texts(&self) -> Vec<(String, &Text)> {
        let mut out = Vec::new();
        match self {
            Self::Decision(d, _) => {
                out.push(("title".to_owned(), &d.title));
                out.push(("text".to_owned(), &d.text));
                out.push(("why".to_owned(), &d.why));
                for (k, alt) in d.alternatives.iter().enumerate() {
                    out.push((format!("alternatives[{k}]"), alt));
                }
            }
            Self::Question(q, _) => {
                out.push(("text".to_owned(), &q.text));
                if let Some(t) = &q.default {
                    out.push(("default".to_owned(), t));
                }
                if let Some(t) = &q.answer {
                    out.push(("answer".to_owned(), t));
                }
            }
        }
        out
    }
}

fn collect<'a>(blocks: &'a [Block], at: &str, out: &mut Vec<Entry<'a>>) {
    for (j, block) in blocks.iter().enumerate() {
        let bat = format!("{at}.blocks[{j}]");
        match block {
            Block::Decisions(items) => {
                for (k, d) in items.iter().enumerate() {
                    out.push(Entry::Decision(d, format!("{bat}.decisions[{k}] (id {})", d.id)));
                }
            }
            Block::Questions(items) => {
                for (k, q) in items.iter().enumerate() {
                    out.push(Entry::Question(q, format!("{bat}.questions[{k}] (id {})", q.id)));
                }
            }
            Block::LangSplit(inner) => collect(inner, &format!("{bat}.lang_split"), out),
            Block::Plain(inner) => collect(inner, &format!("{bat}.plain"), out),
            Block::Scientific(inner) => collect(inner, &format!("{bat}.scientific"), out),
            _ => {}
        }
    }
}

/// Every finding of the item rules. `sources` are the Markdown sources as (file name, text).
#[must_use]
pub fn item_findings(spec: &Spec, sources: &[(String, String)]) -> Vec<Finding> {
    let mut items = Vec::new();
    for (i, tab) in spec.tabs.iter().enumerate() {
        collect(&tab.blocks, &format!("tabs[{i}] (id {})", tab.id), &mut items);
    }
    let mut out = Vec::new();
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();
    for it in &items {
        if !is_item_id(it.id(), it.prefix()) {
            out.push(Finding::new(
                ITEM_ID_FORM,
                it.at(),
                format!("id {:?} must look like {}-1", it.id(), it.prefix()),
            ));
        }
        if let Some(prev) = first.get(it.id()) {
            out.push(Finding::new(
                ITEM_ID_DUPLICATE,
                it.at(),
                format!("id {} is used again (first at {prev})", it.id()),
            ));
        } else {
            first.insert(it.id(), it.at());
        }
    }
    let decisions: Vec<&Decision> = items
        .iter()
        .filter_map(|it| match it {
            Entry::Decision(d, _) => Some(*d),
            Entry::Question(..) => None,
        })
        .collect();
    for it in &items {
        match it {
            Entry::Decision(d, at) => decision_refs(d, at, &decisions, &mut out),
            Entry::Question(q, at) => question_rules(q, at, &first, &mut out),
        }
        for (field, text) in it.texts() {
            for (lang, s) in text {
                for (_, r) in item_refs(s) {
                    if !first.contains_key(r) {
                        out.push(unresolved(&format!("{}.{field}.{lang}", it.at()), r));
                    }
                }
            }
        }
    }
    // A docs site without a decision or question has nothing to refer to: a `D-1` in its prose is an example.
    let docs_prose = spec.site.is_some() && items.is_empty();
    for (name, text) in sources.iter().filter(|_| !docs_prose) {
        for (n, line) in text.lines().enumerate() {
            for (_, r) in item_refs(line) {
                if !first.contains_key(r) {
                    out.push(unresolved(&format!("{name}:{}", n + 1), r));
                }
            }
        }
    }
    out
}

fn decision_refs(d: &Decision, at: &str, decisions: &[&Decision], out: &mut Vec<Finding>) {
    if let Some(s) = &d.supersedes
        && (s == &d.id || !decisions.iter().any(|o| &o.id == s))
    {
        out.push(Finding::new(
            ITEM_REF_UNRESOLVED,
            format!("{at}.supersedes"),
            format!("{s} is not another decision of the page"),
        ));
    }
    if d.status == DecisionStatus::Superseded
        && !decisions.iter().any(|o| o.supersedes.as_deref() == Some(d.id.as_str()))
    {
        out.push(Finding::new(
            ITEM_REF_UNRESOLVED,
            at,
            format!("{} is superseded, but no decision names it in supersedes", d.id),
        ));
    }
}

fn question_rules(q: &Question, at: &str, ids: &BTreeMap<&str, &str>, out: &mut Vec<Finding>) {
    for (k, b) in q.blocks.iter().enumerate() {
        if b == &q.id || !ids.contains_key(b.as_str()) {
            out.push(Finding::new(
                ITEM_REF_UNRESOLVED,
                format!("{at}.blocks[{k}]"),
                format!("{b} is not another item of the page"),
            ));
        }
    }
    match (q.status, &q.answer) {
        (QuestionStatus::Answered, None) => out.push(Finding::new(
            QUESTION_ANSWER,
            at,
            "an answered question needs its answer",
        )),
        (QuestionStatus::Open | QuestionStatus::Dropped, Some(_)) => out.push(Finding::new(
            QUESTION_ANSWER,
            format!("{at}.answer"),
            format!(
                "only an answered question has an answer (status is {})",
                q.status.name()
            ),
        )),
        _ => {}
    }
}

fn unresolved(at: &str, r: &str) -> Finding {
    Finding::new(
        TEXT_REF_UNRESOLVED,
        at,
        format!("{r} names no decision or question of the page"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_ids_have_the_form() {
        assert!(is_item_id("D-1", 'D'));
        assert!(is_item_id("Q-12", 'Q'));
        for bad in ["D-0", "D-01", "D-", "D1", "Q-1", "d-1", "D-1a"] {
            assert!(!is_item_id(bad, 'D'), "{bad}");
        }
    }

    #[test]
    fn refs_are_whole_words() {
        let found: Vec<&str> = item_refs("See D-1, (Q-20) and Q-3.")
            .into_iter()
            .map(|(_, r)| r)
            .collect();
        assert_eq!(found, ["D-1", "Q-20", "Q-3"]);
        for none in ["ABC-D-1", "Q-1x", "XD-2", "D-", "hq#190", "COVID-19"] {
            assert!(item_refs(none).is_empty(), "{none}");
        }
        // byte offset: seven two-byte Cyrillic letters and a space
        assert_eq!(item_refs("Рішення D-4 діє"), [(15, "D-4")]);
    }
}
