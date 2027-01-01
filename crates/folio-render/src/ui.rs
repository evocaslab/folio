//! The built-in interface text of the page chrome: a plain key to text map per language (`assets/ui.<lang>.yaml`),
//! embedded at compile time. No plural rules: interface strings avoid counts (design decision 4).
//!
//! An `overview.yaml` may override a key in `ui:`; a content language without a built-in map falls back to English.

use std::collections::BTreeMap;

use folio_core::{Language, Text};

use crate::RenderError;

/// The keys every `ui.<lang>.yaml` has, in a fixed order (the ones `render` asks for).
#[cfg(test)]
const KEYS: [&str; 89] = [
    "appearance",
    "contrast",
    "contrast-default",
    "contrast-strong",
    "font-size",
    "reduce-motion",
    "reset",
    "rule-index",
    "rule-what",
    "rule-fix",
    "rule-basis",
    "rule-bad",
    "rule-good",
    "rule-reason",
    "rule-paths",
    "rule-skips",
    "rule-args",
    "rule-since",
    "rule-weight",
    "rule-options",
    "rule-off",
    "rule-outside",
    "fix-safe",
    "fix-unsafe",
    "fix-none",
    "basis-sourced",
    "basis-measured",
    "basis-judgment",
    "collapse-all",
    "expand-all",
    "show-all-tabs",
    "print-tab",
    "level",
    "level-plain",
    "level-scientific",
    "theme-light",
    "theme-dark",
    "theme-system",
    "about",
    "close",
    "copy-diagnostics",
    "copy-failed",
    "see-also",
    "glossary-az",
    "footer",
    "skip",
    "tabs",
    "lang",
    "theme",
    "print",
    "search",
    "search-none",
    "mentioned-in",
    "filter",
    "sort",
    "copy",
    "copied",
    "wrap",
    "contents",
    "why",
    "alternatives",
    "supersedes",
    "evidence",
    "default",
    "answer",
    "blocks",
    "status-proposed",
    "status-accepted",
    "status-superseded",
    "status-rejected",
    "status-open",
    "status-answered",
    "status-dropped",
    "untranslated",
    "feature-built",
    "feature-partial",
    "feature-planned",
    "chart-data",
    "chart-zoom-in",
    "chart-zoom-out",
    "chart-plot",
    "menu",
    "footer-links",
    "analytics",
    "not-found",
    "back-home",
    "breadcrumb",
    "share",
    "section-link",
];

/// The language used when a content language has no built-in map.
const FALLBACK: &str = "en";

/// The embedded maps, by language code (sorted).
const SOURCES: [(&str, &str); 3] = [
    ("en", include_str!("../assets/ui.en.yaml")),
    ("ru", include_str!("../assets/ui.ru.yaml")),
    ("uk", include_str!("../assets/ui.uk.yaml")),
];

/// Parsed interface maps: language, then key, then text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Interface(BTreeMap<String, BTreeMap<String, String>>);

impl Interface {
    /// Parse the embedded maps.
    ///
    /// # Errors
    ///
    /// [`RenderError::Interface`] when an embedded file does not parse (a build bug; the unit tests catch it).
    pub(crate) fn builtin() -> Result<Self, RenderError> {
        let mut by_lang = BTreeMap::new();
        for (lang, text) in SOURCES {
            let map: BTreeMap<String, String> =
                serde_saphyr::from_str(text).map_err(|e| RenderError::Interface(format!("ui.{lang}.yaml: {e}")))?;
            by_lang.insert(lang.to_owned(), map);
        }
        Ok(Self(by_lang))
    }

    /// The text of `key` in every content language: the spec's override when given, else the built-in map of the
    /// language, else the English one.
    pub(crate) fn text(&self, key: &str, over: Option<&Text>, langs: &[Language]) -> Text {
        let mut out = Text::new();
        for l in langs {
            let given = over.and_then(|t| t.get(&l.code));
            let builtin = || {
                self.0
                    .get(&l.code)
                    .or_else(|| self.0.get(FALLBACK))
                    .and_then(|m| m.get(key))
            };
            if let Some(s) = given.or_else(builtin) {
                out.insert(l.code.clone(), s.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use std::collections::BTreeSet;

    use super::*;

    fn lang(code: &str) -> Language {
        Language {
            code: code.to_owned(),
            label: code.to_uppercase(),
            name: code.to_owned(),
            status: folio_core::LangStatus::Required,
        }
    }

    #[test]
    fn every_language_has_exactly_the_keys() {
        let ui = Interface::builtin().unwrap();
        let want: BTreeSet<&str> = KEYS.into_iter().collect();
        for required in ["en", "uk", "ru"] {
            let map =
                ui.0.get(required)
                    .unwrap_or_else(|| panic!("no built-in ui.{required}.yaml"));
            let have: BTreeSet<&str> = map.keys().map(String::as_str).collect();
            let missing: Vec<_> = want.difference(&have).collect();
            let extra: Vec<_> = have.difference(&want).collect();
            assert!(missing.is_empty(), "ui.{required}.yaml misses keys {missing:?}");
            assert!(extra.is_empty(), "ui.{required}.yaml has unknown keys {extra:?}");
            for (k, v) in map {
                assert!(!v.trim().is_empty(), "ui.{required}.yaml: {k} is empty");
            }
        }
    }

    #[test]
    fn override_wins_and_unknown_language_falls_back_to_english() {
        let ui = Interface::builtin().unwrap();
        let langs = [lang("uk"), lang("de")];
        let t = ui.text("print", None, &langs);
        assert_eq!(t.get("uk").map(String::as_str), Some("Друк"));
        assert_eq!(t.get("de").map(String::as_str), Some("Print"));
        let over = Text::from([("de".to_owned(), "Drucken".to_owned())]);
        let t = ui.text("print", Some(&over), &langs);
        assert_eq!(t.get("de").map(String::as_str), Some("Drucken"));
        assert_eq!(t.get("uk").map(String::as_str), Some("Друк"));
    }
}
