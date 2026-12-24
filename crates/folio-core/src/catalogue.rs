//! A checker's rule export, `rule-catalogue/1`: what the `rules` block shows.
//!
//! The shape is the one of ommascore's `schema/rule-catalogue-1.schema.json`, which is closed: an unknown key, a
//! missing field or a wrong value is an error here, so a page is never built from half of an export. Every struct is
//! read from a JSON object only (serde would also take an array, field by position).

use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserialize, DeserializeOwned, Deserializer, MapAccess, Visitor};

/// The schema id folio reads.
pub const CATALOGUE_SCHEMA_ID: &str = "rule-catalogue/1";

/// Why an export could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CatalogueError {
    /// Another schema id, or none.
    #[error("unknown schema {found}: folio reads \"{CATALOGUE_SCHEMA_ID}\"")]
    Schema {
        /// The `schema` value as written, or `(none)`.
        found: String,
    },
    /// The text is not JSON, or does not have the shape.
    #[error("not a {CATALOGUE_SCHEMA_ID} file: {0}")]
    Shape(String),
}

/// A value that must be written as a JSON object.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct OnlyMap<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for OnlyMap<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        de.deserialize_map(OnlyMap(PhantomData))
    }
}

fn object<'de, D: Deserializer<'de>, T: Deserialize<'de>>(de: D) -> Result<T, D::Error> {
    Object::<T>::deserialize(de).map(|o| o.0)
}

fn objects<'de, D: Deserializer<'de>, T: Deserialize<'de>>(de: D) -> Result<Vec<T>, D::Error> {
    Vec::<Object<T>>::deserialize(de).map(|all| all.into_iter().map(|o| o.0).collect())
}

/// An optional key: left out, or a value. `null` is not a value of the schema.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(de: D) -> Result<Option<T>, D::Error> {
    T::deserialize(de).map(Some)
}

fn present_objects<'de, D: Deserializer<'de>, T: Deserialize<'de>>(de: D) -> Result<Option<Vec<T>>, D::Error> {
    objects(de).map(Some)
}

/// The rules of one tool and what its config makes of them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    /// [`CATALOGUE_SCHEMA_ID`].
    pub schema: String,
    /// The name of the tool.
    pub tool: String,
    /// Its version.
    pub version: String,
    /// The rules, in report order.
    #[serde(deserialize_with = "objects")]
    pub rules: Vec<CatalogueRule>,
    /// The checks outside the catalogue that the config names.
    #[serde(deserialize_with = "objects")]
    pub outside: Vec<OutsideCheck>,
}

/// One rule.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogueRule {
    /// Stable, kebab-case.
    pub id: String,
    /// A few words.
    pub name: String,
    /// What it finds.
    pub what: String,
    /// Why that matters.
    pub why: String,
    /// An input that raises the rule.
    #[serde(deserialize_with = "object")]
    pub bad: RuleExample,
    /// An input that does not.
    #[serde(deserialize_with = "object")]
    pub good: RuleExample,
    /// What to do about a finding.
    pub fix: String,
    /// Whether the tool can do it.
    pub autofix: Autofix,
    /// 0 to 100.
    pub weight: u8,
    /// What the rule rests on.
    #[serde(deserialize_with = "object")]
    pub basis: Basis,
    /// The version of the tool that added it.
    pub since: String,
    /// The keys a config may set for it.
    pub options: Vec<String>,
    /// Whether the rule runs.
    pub on: bool,
    /// Why it is off or limited to some paths.
    #[serde(default, deserialize_with = "present")]
    pub reason: Option<String>,
    /// The paths it is limited to.
    #[serde(default, deserialize_with = "present")]
    pub paths: Option<Vec<String>>,
    /// The paths whose findings the config skips.
    #[serde(default, deserialize_with = "present_objects")]
    pub skips: Option<Vec<RuleSkip>>,
}

/// A check of another tool that the config names.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutsideCheck {
    /// The id the config uses.
    pub id: String,
    /// Whether it runs.
    pub on: bool,
    /// Why it is off or limited to some paths.
    #[serde(default, deserialize_with = "present")]
    pub reason: Option<String>,
    /// The paths it is limited to.
    #[serde(default, deserialize_with = "present")]
    pub paths: Option<Vec<String>>,
    /// The paths whose findings the config skips.
    #[serde(default, deserialize_with = "present_objects")]
    pub skips: Option<Vec<RuleSkip>>,
}

/// A skip of the config.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSkip {
    /// The paths, as a pattern.
    pub path: String,
    /// Why.
    pub reason: String,
    /// The day it was added.
    #[serde(default, deserialize_with = "present")]
    pub added: Option<String>,
}

/// Whether the tool can fix a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Autofix {
    /// The result behaves the same: applied on request.
    Safe,
    /// The result may behave differently: only shown.
    Unsafe,
    /// No automatic fix.
    None,
}

impl Autofix {
    /// The word of the export (also the interface text key `fix-<name>`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Unsafe => "unsafe",
            Self::None => "none",
        }
    }
}

/// What a rule rests on: `detail` is the link of `sourced`, the measurement of `measured`; `judgment` has none.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Basis {
    /// Which of the three.
    pub kind: BasisKind,
    /// The link or the measurement.
    #[serde(default, deserialize_with = "present")]
    pub detail: Option<String>,
}

/// The kind of a [`Basis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BasisKind {
    /// A published source.
    Sourced,
    /// A measurement.
    Measured,
    /// A choice of the authors.
    Judgment,
}

impl BasisKind {
    /// The word of the export (also the interface text key `basis-<name>`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sourced => "sourced",
            Self::Measured => "measured",
            Self::Judgment => "judgment",
        }
    }
}

/// An input small enough to read: one `text`, or `files` with the `args` of the check command.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleExample {
    /// One text, for a tool that checks single files.
    #[serde(default, deserialize_with = "present")]
    pub text: Option<String>,
    /// The text of each file by its path.
    #[serde(default, deserialize_with = "present")]
    pub files: Option<BTreeMap<String, String>>,
    /// The arguments of the check command.
    #[serde(default, deserialize_with = "present")]
    pub args: Option<Vec<String>>,
}

/// Read an export.
///
/// # Errors
///
/// [`CatalogueError::Schema`] for another schema id, else [`CatalogueError::Shape`] with the first thing wrong.
pub fn parse_catalogue(text: &str) -> Result<Catalogue, CatalogueError> {
    // the schema id first: another version of the shape should say so, not name its first new key
    #[derive(serde::Deserialize)]
    struct Head {
        #[serde(default)]
        schema: Option<serde_json::Value>,
    }
    let head: Head = read::<Object<Head>>(text)?.0;
    match head.schema {
        Some(serde_json::Value::String(id)) if id == CATALOGUE_SCHEMA_ID => {}
        other => {
            return Err(CatalogueError::Schema {
                found: other.map_or_else(|| "(none)".to_owned(), |v| v.to_string()),
            });
        }
    }
    let catalogue = read::<Object<Catalogue>>(text)?.0;
    check(&catalogue).map_err(CatalogueError::Shape)?;
    Ok(catalogue)
}

fn read<T: DeserializeOwned>(text: &str) -> Result<T, CatalogueError> {
    serde_json::from_str(text).map_err(|e| CatalogueError::Shape(e.to_string()))
}

/// What the types cannot say: non-empty texts, the form of a rule id, and which keys go together.
fn check(c: &Catalogue) -> Result<(), String> {
    filled("tool", &c.tool)?;
    filled("version", &c.version)?;
    let mut ids = BTreeSet::new();
    for (i, r) in c.rules.iter().enumerate() {
        let at = format!("rules[{i}] (id {:?})", r.id);
        if !is_rule_id(&r.id) {
            return Err(format!(
                "{at}: id must be lower-case letters and digits joined by single dashes"
            ));
        }
        if !ids.insert(r.id.as_str()) {
            return Err(format!("{at}: the id is used twice"));
        }
        for (key, value) in [
            ("name", &r.name),
            ("what", &r.what),
            ("why", &r.why),
            ("fix", &r.fix),
            ("since", &r.since),
        ] {
            filled(&format!("{at}.{key}"), value)?;
        }
        if r.weight > 100 {
            return Err(format!("{at}.weight: {} is over 100", r.weight));
        }
        example(&format!("{at}.bad"), &r.bad)?;
        example(&format!("{at}.good"), &r.good)?;
        match (r.basis.kind, &r.basis.detail) {
            (BasisKind::Judgment, Some(_)) => return Err(format!("{at}.basis: judgment has no detail")),
            (BasisKind::Sourced | BasisKind::Measured, None) => {
                return Err(format!("{at}.basis: {} needs a detail", r.basis.kind.name()));
            }
            _ => {}
        }
        state(&at, r.on, r.reason.as_deref(), r.paths.as_deref(), r.skips.as_deref())?;
    }
    for (i, o) in c.outside.iter().enumerate() {
        let at = format!("outside[{i}] (id {:?})", o.id);
        filled(&format!("{at}.id"), &o.id)?;
        state(&at, o.on, o.reason.as_deref(), o.paths.as_deref(), o.skips.as_deref())?;
    }
    Ok(())
}

fn state(
    at: &str,
    on: bool,
    reason: Option<&str>,
    paths: Option<&[String]>,
    skips: Option<&[RuleSkip]>,
) -> Result<(), String> {
    match reason {
        Some(reason) => filled(&format!("{at}.reason"), reason)?,
        None if !on => return Err(format!("{at}: a rule that is off needs a reason")),
        None if paths.is_some() => return Err(format!("{at}: paths need a reason")),
        None => {}
    }
    if paths.is_some_and(<[String]>::is_empty) {
        return Err(format!("{at}.paths: an empty list (leave the key out)"));
    }
    if skips.is_some_and(<[RuleSkip]>::is_empty) {
        return Err(format!("{at}.skips: an empty list (leave the key out)"));
    }
    for (k, skip) in skips.unwrap_or_default().iter().enumerate() {
        filled(&format!("{at}.skips[{k}].reason"), &skip.reason)?;
    }
    Ok(())
}

fn example(at: &str, e: &RuleExample) -> Result<(), String> {
    match (&e.text, &e.files, &e.args) {
        (Some(_), None, None) | (None, Some(_), Some(_)) => Ok(()),
        _ => Err(format!("{at}: an example is either `text`, or `files` with `args`")),
    }
}

fn filled(at: &str, value: &str) -> Result<(), String> {
    if value.is_empty() {
        Err(format!("{at}: must not be empty"))
    } else {
        Ok(())
    }
}

/// `^[a-z0-9]+(-[a-z0-9]+)*$`, the schema's pattern.
fn is_rule_id(id: &str) -> bool {
    id.split('-')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code: a panic is the failure report")]

    use super::*;

    const EMPTY: &str = r#"{"schema": "rule-catalogue/1", "tool": "t", "version": "1", "rules": [], "outside": []}"#;

    #[test]
    fn an_export_without_rules_reads() {
        assert_eq!(parse_catalogue(EMPTY).unwrap().tool, "t");
    }

    #[test]
    fn an_array_is_not_an_object_and_a_missing_id_is_named() {
        let as_list = r#"["rule-catalogue/1", "t", "1", [], []]"#;
        assert!(matches!(parse_catalogue(as_list), Err(CatalogueError::Shape(_))));
        assert_eq!(
            parse_catalogue(r#"{"tool": "t"}"#),
            Err(CatalogueError::Schema {
                found: "(none)".to_owned()
            })
        );
    }

    #[test]
    fn rule_ids_are_kebab_case() {
        for good in ["a", "a1-b2", "no-latest"] {
            assert!(is_rule_id(good), "{good}");
        }
        for bad in ["", "-a", "a-", "a--b", "A", "a_b", "a b"] {
            assert!(!is_rule_id(bad), "{bad}");
        }
    }
}
