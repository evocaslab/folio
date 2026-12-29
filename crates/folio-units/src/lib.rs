//! The translation-unit format of [folio](https://github.com/evocaslab/folio): read a unit file and tell which
//! translations are stale. It is pure: it takes the file's text and the English text, and touches no file system.
//!
//! A unit file (`i18n/<lang>/<doc>.yaml` in a folio page of schema 2) is a YAML list of units `{id, src, text,
//! state}`: `id` is the key of the English text, `src` the [`src_hash`] of the English text it translates, `text` the
//! translation and `state` how far it has come (`translated` when left out). An edit of the English changes its hash,
//! which makes the unit stale.
//!
//! ```
//! let units = folio_units::parse_units("- {id: title, src: 185f8db32271, text: Привіт}\n")?;
//! assert!(units[0].is_current("Hello"));
//! assert!(!units[0].is_current("Hello, world"));
//! # Ok::<(), folio_units::ParseError>(())
//! ```

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// How far a translation has come (after XLIFF's states).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitState {
    /// Written by a person or a model.
    #[default]
    Translated,
    /// Checked by a second reader.
    Reviewed,
}

/// One translated text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    /// Key of the English text.
    pub id: String,
    /// [`src_hash`] of the English text this translates.
    pub src: String,
    /// The translation.
    pub text: String,
    /// How far it has come.
    #[serde(default)]
    pub state: UnitState,
}

impl Unit {
    /// True when this translates `english` as it reads now; false means the unit is stale.
    #[must_use]
    pub fn is_current(&self, english: &str) -> bool {
        self.src == src_hash(english)
    }
}

/// A unit file that is not a list of units.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ParseError(String);

/// The units of a unit file's text, in file order. Ids and hashes are not checked: a repeated id or a malformed `src`
/// ([`is_src_hash`]) is returned as written.
///
/// # Errors
///
/// A [`ParseError`] for text that is not YAML, is not a list, or holds a unit with a missing or unknown field or an
/// unknown state.
pub fn parse_units(yaml: &str) -> Result<Vec<Unit>, ParseError> {
    serde_saphyr::from_str(yaml).map_err(|e| ParseError(e.to_string()))
}

/// The first 12 lower-case hex digits of the SHA-256 of `english`, normalised: line ends as `\n`, trailing spaces
/// of each line dropped, leading and trailing blank lines dropped.
#[must_use]
pub fn src_hash(english: &str) -> String {
    use std::fmt::Write as _;
    let norm: Vec<&str> = english.lines().map(str::trim_end).collect();
    let joined = norm.join("\n");
    let digest = Sha256::digest(joined.trim().as_bytes());
    let mut out = String::with_capacity(12);
    for b in digest.iter().take(6) {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// True when `s` has the form of a [`src_hash`].
#[must_use]
pub fn is_src_hash(s: &str) -> bool {
    s.len() == 12 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_the_start_of_the_sha_256() {
        // sha256("Hello") = 185f8db32271fe25...
        assert_eq!(src_hash("Hello"), "185f8db32271");
    }

    #[test]
    fn the_hash_ignores_line_ends_trailing_space_and_outer_blank_lines() {
        assert_eq!(src_hash("\n\na  \r\nb\n\n"), src_hash("a\nb"));
        assert_ne!(src_hash("a\nb"), src_hash("a b"));
        assert_ne!(src_hash("a"), src_hash("b"));
    }

    #[test]
    fn only_12_lower_case_hex_digits_are_a_hash() {
        assert!(is_src_hash("0123456789ab"));
        for bad in ["", "0123456789a", "0123456789abc", "0123456789AB", "0123456789ag"] {
            assert!(!is_src_hash(bad), "{bad}");
        }
    }

    #[test]
    fn a_unit_file_is_a_list_of_units_with_a_default_state() -> Result<(), ParseError> {
        let units = parse_units(
            "- id: title\n  src: 185f8db32271\n  text: Привіт\n- {id: s1.b1, src: x, text: \"a\\nb\", state: reviewed}\n",
        )?;
        assert_eq!(
            units,
            [
                Unit {
                    id: "title".to_owned(),
                    src: "185f8db32271".to_owned(),
                    text: "Привіт".to_owned(),
                    state: UnitState::Translated,
                },
                Unit {
                    id: "s1.b1".to_owned(),
                    src: "x".to_owned(),
                    text: "a\nb".to_owned(),
                    state: UnitState::Reviewed,
                },
            ]
        );
        Ok(())
    }

    #[test]
    fn a_bad_unit_is_refused() {
        for bad in [
            "- {id: a, src: b}\n",
            "- {id: a, src: b, text: c, note: d}\n",
            "- {id: a, src: b, text: c, state: final}\n",
            "id: a\n",
        ] {
            assert!(parse_units(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_unit_is_stale_once_the_english_changes() -> Result<(), ParseError> {
        let units = parse_units("- {id: title, src: 185f8db32271, text: Привіт}\n")?;
        assert!(units.iter().all(|u| u.is_current("Hello  \n")));
        assert!(!units.iter().any(|u| u.is_current("Hello!")));
        Ok(())
    }
}
