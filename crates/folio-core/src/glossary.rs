//! The rules of `folio check` over the glossary: entries are well formed and unique, `see` names entries, every
//! `[[id]]` marker in the page text names an entry, and every entry is used.
//!
//! Pure, like [`crate::rules`]. The linking itself (first use of a term, per section and language) is done by
//! `folio-render`, which reports which `(entry, language)` pairs it linked and which markers named no entry; this
//! module turns that report into findings ([`usage_findings`]).

use std::collections::{BTreeMap, BTreeSet};

use crate::check::Finding;
use crate::model::{Matches, Term};

/// A glossary entry is malformed: a bad or repeated id, a repeated term, a `see` or `match` that names nothing.
pub const GLOSSARY_ENTRY: &str = "glossary-entry";
/// A `[[id]]` marker in the page text names no glossary entry.
pub const GLOSSARY_UNKNOWN: &str = "glossary-unknown";
/// A glossary entry is linked nowhere on the page (an error), or in one language only (a warning).
pub const GLOSSARY_UNUSED: &str = "glossary-unused";

/// True when `id` is lower-case letters and digits in groups joined by single dashes.
#[must_use]
pub fn is_term_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .split('-')
            .all(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// The findings of the entries themselves. `at` is the path of the block; `langs` the page languages (texts are
/// checked by the contract, not here).
#[must_use]
pub fn entry_findings(terms: &[Term], langs: &[&str], at: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let ids: BTreeSet<&str> = terms.iter().map(|t| t.id.as_str()).collect();
    let mut seen_ids = BTreeSet::new();
    let mut seen_terms: BTreeMap<(String, String), &str> = BTreeMap::new();
    for t in terms {
        let here = format!("{at} (entry {})", t.id);
        let bad = |msg: String| Finding::new(GLOSSARY_ENTRY, here.clone(), msg);
        if !is_term_id(&t.id) {
            out.push(bad(format!(
                "id {:?} must be lower-case letters, digits and single dashes",
                t.id
            )));
        }
        if !seen_ids.insert(t.id.as_str()) {
            out.push(bad(format!("id {} is used twice", t.id)));
        }
        for other in &t.see {
            if other == &t.id {
                out.push(bad("see names the entry itself".to_owned()));
            } else if !ids.contains(other.as_str()) {
                out.push(bad(format!("see names {other}, which is no entry")));
            }
        }
        for lang in langs {
            if let Some(name) = t.name.get(*lang) {
                let key = ((*lang).to_owned(), name.trim().to_lowercase());
                if let Some(first) = seen_terms.insert(key, t.id.as_str()) {
                    out.push(bad(format!("term {name:?} ({lang}) is also the term of {first}")));
                }
            }
        }
        if let Matches::ByLang(by) = &t.matches {
            for lang in by.keys().filter(|k| !langs.contains(&k.as_str())) {
                out.push(bad(format!("match has language {lang}, which the page does not list")));
            }
        }
    }
    out
}

/// The findings of use: `used` holds the `(entry id, language)` pairs that got a link, `unknown` the
/// `(marker id, language)` pairs whose marker named no entry.
#[must_use]
pub fn usage_findings(
    terms: &[Term],
    langs: &[&str],
    used: &BTreeSet<(String, String)>,
    unknown: &BTreeSet<(String, String)>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (id, lang) in unknown {
        out.push(Finding::new(
            GLOSSARY_UNKNOWN,
            format!("[[{id}]] ({lang})"),
            "names no glossary entry (add it to the glossary file or fix the id)",
        ));
    }
    for t in terms {
        let missing: Vec<&str> = langs
            .iter()
            .copied()
            .filter(|l| !used.contains(&(t.id.clone(), (*l).to_owned())))
            .collect();
        let path = format!("glossary.{}", t.id);
        if missing.len() == langs.len() && !langs.is_empty() {
            out.push(Finding::new(
                GLOSSARY_UNUSED,
                path,
                "is linked nowhere on the page: write `[[id]]` where it is used, give it `match` patterns, or remove the entry",
            ));
        } else if !missing.is_empty() {
            out.push(Finding::warning(
                GLOSSARY_UNUSED,
                path,
                format!("is not linked in {}", missing.join(", ")),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Text;

    fn term(id: &str, name: &str) -> Term {
        Term {
            id: id.to_owned(),
            name: Text::english(name),
            def: Text::english("A definition."),
            matches: Matches::default(),
            see: Vec::new(),
        }
    }

    #[test]
    fn ids_have_the_form() {
        assert!(is_term_id("gate"));
        assert!(is_term_id("two-words2"));
        for bad in ["", "Gate", "a--b", "-a", "a-", "a b", "а"] {
            assert!(!is_term_id(bad), "{bad:?}");
        }
    }

    #[test]
    fn entries_are_checked() {
        let mut a = term("a", "Alpha");
        a.see = vec!["a".to_owned(), "zz".to_owned()];
        let b = term("a", "alpha");
        let found = entry_findings(&[a, b], &["en"], "glossary");
        let messages: Vec<&str> = found.iter().map(|f| f.message.as_str()).collect();
        assert!(messages.iter().any(|m| m.contains("itself")));
        assert!(messages.iter().any(|m| m.contains("zz")));
        assert!(messages.iter().any(|m| m.contains("used twice")));
        assert!(messages.iter().any(|m| m.contains("also the term")));
        assert!(found.iter().all(|f| f.code == GLOSSARY_ENTRY));
    }

    #[test]
    fn usage_names_unused_and_unknown() {
        let terms = [term("a", "Alpha"), term("b", "Beta")];
        let used = BTreeSet::from([("a".to_owned(), "en".to_owned())]);
        let unknown = BTreeSet::from([("zz".to_owned(), "en".to_owned())]);
        let found = usage_findings(&terms, &["en", "uk"], &used, &unknown);
        let shown: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert_eq!(found.len(), 3, "{shown:?}");
        assert!(found[0].code == GLOSSARY_UNKNOWN && !found[0].warning);
        assert!(found[1].path == "glossary.a" && found[1].warning);
        assert!(found[2].path == "glossary.b" && !found[2].warning);
    }

    #[test]
    fn patterns_list_the_term_first() {
        let mut t = term("a", "Alpha");
        t.matches = Matches::All(vec!["alphas".to_owned()]);
        assert_eq!(t.patterns("en"), ["Alpha", "alphas"]);
        assert_eq!(t.patterns("uk"), ["alphas"]);
    }
}
