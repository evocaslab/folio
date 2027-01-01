//! The data model read from `overview.yaml` (provisional "schema 0" of the walking skeleton).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The `overview.yaml` schema number with every text as a map of languages.
pub const SCHEMA: u32 = 1;

/// The `overview.yaml` schema number with English-only texts and translations in i18n units (see [`crate::i18n`]).
pub const SCHEMA_I18N: u32 = 2;

/// The language every schema-2 text and source is written in.
pub const SOURCE_LANG: &str = "en";

use crate::catalogue::Catalogue;
use crate::chart::Chart;
use crate::diagram::Diagram;
use crate::fragment::Fragment;
use crate::source::MdSource;

/// A text in every content language, keyed by language code.
///
/// In the spec it is written either as a map (`{uk: .., en: ..}`, schema 1) or as one English string (schema 2),
/// which reads as `{en: ..}`; the loader then fills the other languages from the i18n units. A text holding only
/// English is written back as the plain string.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Text(BTreeMap<String, String>);

impl Text {
    /// An empty text.
    #[must_use]
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// A text with only the English string `s`.
    #[must_use]
    pub fn english(s: impl Into<String>) -> Self {
        Self(BTreeMap::from([(SOURCE_LANG.to_owned(), s.into())]))
    }
}

impl std::ops::Deref for Text {
    type Target = BTreeMap<String, String>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Text {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<const N: usize> From<[(String, String); N]> for Text {
    fn from(pairs: [(String, String); N]) -> Self {
        Self(BTreeMap::from(pairs))
    }
}

impl FromIterator<(String, String)> for Text {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<'a> IntoIterator for &'a Text {
    type Item = (&'a String, &'a String);
    type IntoIter = std::collections::btree_map::Iter<'a, String, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// How a text may be written: the schema of [`Text`] (and of a one-file `sources`).
#[derive(Deserialize, JsonSchema)]
#[serde(untagged)]
#[expect(dead_code, reason = "only its JSON Schema is used")]
enum OneOrMap {
    /// The English text (schema 2).
    One(String),
    /// The text per language code (schema 1).
    Map(BTreeMap<String, String>),
}

impl JsonSchema for Text {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Text".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        OneOrMap::json_schema(generator)
    }
}

impl Serialize for Text {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        match self.0.get(SOURCE_LANG) {
            Some(en) if self.0.len() == 1 => ser.serialize_str(en),
            _ => self.0.serialize(ser),
        }
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_any(TextVisitor).map(Self)
    }
}

/// Reads a string as `{en: ..}` and a map as itself.
struct TextVisitor;

impl<'de> serde::de::Visitor<'de> for TextVisitor {
    type Value = BTreeMap<String, String>;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an English string or a map of language code to text")
    }

    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
        Ok(BTreeMap::from([(SOURCE_LANG.to_owned(), v.to_owned())]))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = BTreeMap::new();
        while let Some((k, v)) = map.next_entry::<String, String>()? {
            out.insert(k, v);
        }
        Ok(out)
    }
}

/// Whether a content language must be complete.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum LangStatus {
    /// Every unit must be translated and current: a stale or missing unit fails `folio check`.
    #[default]
    Required,
    /// Work in progress: a stale or missing unit is a warning and the page shows the English text there.
    Draft,
}

impl LangStatus {
    /// True for the default, so the key is left out when written.
    #[must_use]
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's skip_serializing_if passes a reference"
    )]
    pub const fn is_required(&self) -> bool {
        matches!(self, Self::Required)
    }
}

/// A content language of the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Language {
    /// Code such as `uk`, used in `lang` and `data-l` attributes.
    pub code: String,
    /// Short label on the language switch button.
    pub label: String,
    /// Full name of the language in itself.
    pub name: String,
    /// Schema 2: whether its translation must be complete (`required`, the default) or may lag (`draft`).
    #[serde(default, skip_serializing_if = "LangStatus::is_required")]
    pub status: LangStatus,
}

/// The two halves of the page wordmark (`Zorb` + `lat`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Wordmark {
    /// The plain first part.
    pub lead: String,
    /// The accented tail.
    pub tail: String,
}

/// Strings of the page chrome. The interface labels are built into folio (en, uk, ru); a key given here overrides
/// them, which a content language without a built-in map needs. Every key is optional.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    /// Skip link text. Optional: overrides folio's built-in interface text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip: Option<Text>,
    /// Label of the tab list. Optional: overrides folio's built-in interface text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs: Option<Text>,
    /// Label of the language switch. Optional: overrides folio's built-in interface text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<Text>,
    /// Label of the theme button. Optional: overrides folio's built-in interface text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<Text>,
    /// Label of the print button. Optional: overrides folio's built-in interface text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<Text>,
    /// First footer sentence. Optional: folio's built-in sentence with the page `name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer: Option<Text>,
    /// The command shown after the footer sentence. Optional: `folio build`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Second footer line. Optional: left out of the page when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Text>,
}

impl Ui {
    /// True when nothing is set (the key is then left out when written).
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// One part of a card: a heading with optional text and chips.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CardPart {
    /// The `h4` heading.
    pub heading: Text,
    /// Optional CSS class of the paragraph (`big`, `muted`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    /// Optional paragraph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<Text>,
    /// Optional chip list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chips: Vec<Chip>,
}

/// The state a status chip names. The chip's text says it in words; the state only picks the look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChipState {
    /// Done or healthy.
    Ok,
    /// Needs attention.
    Warn,
    /// Not done yet.
    Todo,
    /// Cannot move.
    Blocked,
    /// Not checked.
    Unknown,
}

impl ChipState {
    /// The key as written in the spec.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Todo => "todo",
            Self::Blocked => "blocked",
            Self::Unknown => "unknown",
        }
    }
}

/// A chip with a state: `{state: warn, text: ...}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatusChip {
    /// The state.
    pub state: ChipState,
    /// The words shown.
    pub text: Text,
}

/// A chip: a plain text, or a text with a state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Chip {
    /// With a state. Tried first: a plain text's language map never has a `state` key.
    Status(StatusChip),
    /// Text only.
    Plain(Text),
}

impl Chip {
    /// The words shown.
    #[must_use]
    pub const fn text(&self) -> &Text {
        match self {
            Self::Status(c) => &c.text,
            Self::Plain(t) => t,
        }
    }

    /// The words shown, to fill in translations.
    pub const fn text_mut(&mut self) -> &mut Text {
        match self {
            Self::Status(c) => &mut c.text,
            Self::Plain(t) => t,
        }
    }

    /// The state, when the chip has one.
    #[must_use]
    pub const fn state(&self) -> Option<ChipState> {
        match self {
            Self::Status(c) => Some(c.state),
            Self::Plain(_) => None,
        }
    }
}

/// A card is a list of parts.
pub type Card = Vec<CardPart>;

/// How a section fold starts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    /// Open (the default, and always the markup).
    #[default]
    Open,
    /// Closed by the script; a link to it, a search hit and print open it.
    Closed,
}

impl Start {
    /// True for the default, so a serialised block leaves it out.
    #[must_use]
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's skip_serializing_if passes a reference"
    )]
    pub const fn is_open(&self) -> bool {
        matches!(self, Self::Open)
    }
}

/// A block of a tab panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Block {
    /// Render the inner blocks once per language, each in a `div data-l`.
    LangSplit(Vec<Self>),
    /// Content of the plain reading level: shown while the header's level switch says Plain (the default). Without
    /// script both levels show. May wrap or sit inside a split; a level block cannot hold another.
    Plain(Vec<Self>),
    /// Content of the scientific reading level; see [`Block::Plain`].
    Scientific(Vec<Self>),
    /// A heading with its text in every language as inline spans, or in the current language inside a split.
    Heading {
        /// Heading level, 2 to 6.
        level: u8,
        /// The text.
        text: Text,
        /// Optional name of a built-in icon drawn before the text (see [`crate::icons::ICON_NAMES`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// The lead card: a heading and the introduction of the language's Markdown source. Only inside a split.
    Intro(Text),
    /// One numbered Markdown section of the language's source, as a heading and its body. Only inside a split.
    Section {
        /// Section number.
        n: u32,
        /// Heading level.
        level: u8,
        /// `closed`: the fold starts closed once the script runs. The markup is always open.
        #[serde(default, skip_serializing_if = "Start::is_open")]
        start: Start,
        /// Optional name of a built-in icon drawn before the heading (see [`crate::icons::ICON_NAMES`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// Several numbered sections in order. Only inside a split.
    Sections {
        /// Section numbers.
        numbers: Vec<u32>,
        /// Heading level.
        level: u8,
        /// `closed`: every fold of the list starts closed once the script runs.
        #[serde(default, skip_serializing_if = "Start::is_open")]
        start: Start,
    },
    /// A grid of cards. Only inside a split.
    Cards(Vec<Card>),
    /// A fragment (`<id>.fragment.html` with `<id>.fragment.json` beside the spec), with one table of contents.
    /// Not inside a split: the fragment carries every language itself.
    Include(Include),
    /// The decision log: one card per decision, in the given order. Not inside a split: every text carries every
    /// language.
    Decisions(Vec<Decision>),
    /// The open questions: one card per question, in the given order. Not inside a split.
    Questions(Vec<Question>),
    /// The repo's features with their status, read from a features file (see [`Features`]). Only inside a split.
    Features(Features),
    /// The vocabulary: one entry per term, read from a glossary file (see [`Glossary`]); the first use of each term
    /// in the page text links to its entry. Not inside a split: every text carries every language. At most one per
    /// page.
    Glossary(Glossary),
    /// A bar, grouped-bar, line or scatter chart with its data table (see [`Chart`]). Not inside a split: its
    /// texts carry every language.
    Chart(Box<Chart>),
    /// A picture Atlas rendered as SVG, cleaned and written into the page (see [`Diagram`]). Not inside a split:
    /// its texts carry every language.
    Diagram(Box<Diagram>),
    /// A rules reference read from a checker's `rule-catalogue/1` export (see [`Rules`]). Not inside a split: each
    /// rule is written once, its labels in every language. At most one per page.
    Rules(Rules),
}

impl Block {
    /// The blocks a wrapper block holds (`lang_split`, `plain`, `scientific`); `None` for every other block.
    #[must_use]
    pub fn children(&self) -> Option<&[Self]> {
        match self {
            Self::LangSplit(inner) | Self::Plain(inner) | Self::Scientific(inner) => Some(inner),
            _ => None,
        }
    }

    /// Whether this block, or a block inside a wrapper, is a `section` or `sections` block.
    #[must_use]
    pub fn has_section(&self) -> bool {
        match self {
            Self::Section { .. } | Self::Sections { .. } => true,
            other => other.children().is_some_and(|c| c.iter().any(Self::has_section)),
        }
    }

    /// [`Block::children`], mutable.
    pub fn children_mut(&mut self) -> Option<&mut [Self]> {
        match self {
            Self::LangSplit(inner) | Self::Plain(inner) | Self::Scientific(inner) => Some(inner),
            _ => None,
        }
    }
}

/// A `glossary` block: `from` names a YAML file `{terms: [..]}` of [`Term`]s, read by the loader into `items`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Glossary {
    /// Path of the glossary file, inside the page folder (`glossary.yaml`).
    pub from: String,
    /// The terms of that file, in its order; filled by the loader, never written in the spec.
    #[serde(skip)]
    #[schemars(skip)]
    pub items: Vec<Term>,
}

/// One glossary entry. In schema 2 `term` and `def` are English and translate through the spec's units, keyed
/// `glossary.<id>.term` and `glossary.<id>.def`; in schema 1 each is a map of languages.
///
/// A definition may name another entry as `[[id]]` (a link to it).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    /// Lower-case letters, digits and single dashes; unique in the file. Also the `[[id]]` marker in texts.
    pub id: String,
    /// The name of the term, per language.
    #[serde(rename = "term")]
    pub name: Text,
    /// What it means, per language.
    pub def: Text,
    /// Further patterns that count as a use of the term (the `term` itself always does).
    #[serde(default, rename = "match")]
    pub matches: Matches,
    /// Ids of related entries, shown as links under the definition.
    #[serde(default)]
    pub see: Vec<String>,
}

/// The words that link to a glossary entry besides its term: matched without regard to case, as whole words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Matches {
    /// The same patterns in every language (`[API, APIs]`).
    All(Vec<String>),
    /// Patterns per language code (`{uk: [шлюз, шлюзи]}`), for inflected forms.
    ByLang(BTreeMap<String, Vec<String>>),
}

impl Default for Matches {
    fn default() -> Self {
        Self::All(Vec::new())
    }
}

impl Term {
    /// Every pattern that links to this entry in `lang`: its term in that language, then the given patterns.
    #[must_use]
    pub fn patterns(&self, lang: &str) -> Vec<&str> {
        let extra: &[String] = match &self.matches {
            Matches::All(all) => all,
            Matches::ByLang(by) => by.get(lang).map_or(&[], Vec::as_slice),
        };
        self.name
            .get(lang)
            .map(String::as_str)
            .into_iter()
            .chain(extra.iter().map(String::as_str))
            .filter(|p| !p.trim().is_empty())
            .collect()
    }
}

/// A `rules` block: `from` names the JSON a checker prints for its rules (schema `rule-catalogue/1`), read by the
/// loader into `catalogue`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    /// Path of the export, inside the page folder (`rules.json`).
    pub from: String,
    /// What the file holds; filled by the loader, never written in the spec.
    #[serde(skip)]
    #[schemars(skip)]
    pub catalogue: Option<Box<Catalogue>>,
}

/// A `features` block: `from` names the JSON written by HQ's `docs-features list --json` (schema
/// [`FEATURES_SCHEMA`]), read by the loader into `items`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Features {
    /// Path of the features file, inside the page folder (`docs/features.json`).
    pub from: String,
    /// Add a filter box above the cards (needs script; without it every card shows). Default off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filter: bool,
    /// The features of that file, in its order; filled by the loader, never written in the spec.
    #[serde(skip)]
    #[schemars(skip)]
    pub items: Vec<Feature>,
}

/// The features file schema number folio reads.
pub const FEATURES_SCHEMA: u32 = 1;

/// One feature of a features file. Its name and summary are English in the file; schema 2 translates them through
/// the spec's units, keyed `features.<id>.name` and `features.<id>.summary`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    /// The feature id (`f.backlog`).
    pub id: String,
    /// The name.
    pub name: Text,
    /// One sentence on what it does.
    pub summary: Text,
    /// Where it stands.
    pub status: FeatureStatus,
}

/// Where a feature stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum FeatureStatus {
    /// Works as described.
    Built,
    /// Part of it works.
    Partial,
    /// Not built yet.
    Planned,
}

impl FeatureStatus {
    /// The lower-case name, as written in the file (also the interface text key `feature-<name>`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Built => "built",
            Self::Partial => "partial",
            Self::Planned => "planned",
        }
    }
}

/// Where a decision stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DecisionStatus {
    /// Suggested, not yet taken.
    Proposed,
    /// Taken and in force.
    Accepted,
    /// Replaced by a later decision, which names this one in `supersedes`.
    Superseded,
    /// Considered and turned down.
    Rejected,
}

impl DecisionStatus {
    /// The lower-case name, as written in the spec (also the interface text key `status-<name>`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Accepted => "accepted",
            Self::Superseded => "superseded",
            Self::Rejected => "rejected",
        }
    }
}

/// One entry of the decision log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// `D-<n>`: unique on the page, also the card's HTML id.
    pub id: String,
    /// Where it stands.
    pub status: DecisionStatus,
    /// When it was taken: `YYYY-MM` or `YYYY-MM-DD`.
    pub date: String,
    /// Short name.
    pub title: Text,
    /// What was decided.
    pub text: Text,
    /// Why.
    pub why: Text,
    /// The options that were considered and not taken.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<Text>,
    /// The id of the decision this one replaces (`D-<n>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    /// Ids of elements on the page that back it (a fragment section, another item); each becomes an in-page link.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
}

/// Where a question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum QuestionStatus {
    /// Waiting for an answer.
    Open,
    /// Answered: `answer` holds it.
    Answered,
    /// No longer asked.
    Dropped,
}

impl QuestionStatus {
    /// The lower-case name, as written in the spec (also the interface text key `status-<name>`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Answered => "answered",
            Self::Dropped => "dropped",
        }
    }
}

/// One open (or closed) question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// `Q-<n>`: unique on the page, also the card's HTML id.
    pub id: String,
    /// Where it stands.
    pub status: QuestionStatus,
    /// The question.
    pub text: Text,
    /// What holds while there is no answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Text>,
    /// Ids of the decisions and questions that wait on this one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
    /// The answer; required when `status` is `answered`, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Text>,
    /// Where it is tracked, as plain text (`hq#190`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

/// The `include` block: which fragment, and optionally which of its sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Include {
    /// Fragment id: the files are `<id>.fragment.html` and `<id>.fragment.json`; every id inside starts with `<id>-`.
    pub id: String,
    /// Section ids to include, in this order; all sections in manifest order when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<String>>,
}

/// One tab and its panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tab {
    /// Id used for `tab-<id>` and `pan-<id>`.
    pub id: String,
    /// Icon name from the built-in sprite.
    pub icon: String,
    /// Tab label.
    pub label: Text,
    /// Panel content.
    pub blocks: Vec<Block>,
    /// List the headings of the tab's `section` blocks under its title, as links (default off).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub contents: bool,
}

/// A link of the site menu or footer: a label, an address and an optional icon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiteLink {
    /// Link text.
    pub label: Text,
    /// `#id` in the page, or an `https://` address.
    pub href: String,
    /// Optional name of a built-in icon drawn before the label (see [`crate::icons::ICON_NAMES`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// The `site.home` key: the parent site of the breadcrumb.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiteHome {
    /// Link text.
    pub label: Text,
    /// An `https://` address.
    pub href: String,
    /// Optional mark drawn before the label: a path on the page's own host that starts with one `/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<String>,
}

/// Cloudflare Web Analytics, as the org pages count visits: one beacon script, no cookies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Analytics {
    /// The site token of the beacon (public: it is in the page).
    pub cloudflare_token: String,
}

/// The `site:` key: what site mode needs besides the page itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// The public address of the folder, `https://` and ending in `/`: canonical link, sitemap and the 404 page.
    pub url: String,
    /// Description for search results and link previews (`description` and Open Graph).
    pub description: Text,
    /// The way back to the site above this one, drawn as a breadcrumb before the title. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<SiteHome>,
    /// Where the sources are read online, `https://` and ending in `/` (for GitHub:
    /// `https://github.com/<owner>/<repo>/blob/main/`): a relative link in the Markdown, such as `docs/usage.md`,
    /// points there on the site and stays relative in the sources. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Header menu: in-page links, the source repository, the docs root. Optional.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<SiteLink>,
    /// Footer links: licence, security policy, changelog, the way back to all projects. Optional.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footer: Vec<SiteLink>,
    /// Count visits with Cloudflare Web Analytics. Optional: no beacon, and the check allows no outside host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analytics: Option<Analytics>,
}

/// The whole `overview.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Schema number: `1` (the default) or `2` (English texts, translations in i18n units).
    #[serde(default = "default_schema")]
    pub schema: u32,
    /// Product name, for accessible labels.
    pub name: String,
    /// The wordmark of the header. Optional: the `name`, without an accented tail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wordmark: Option<Wordmark>,
    /// Content languages, in switch order; the first is the page default.
    pub languages: Vec<Language>,
    /// Page title per language.
    pub title: Text,
    /// Tagline per language. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tagline: Option<Text>,
    /// Markdown source file per language, relative to the spec; in schema 2 the one English file.
    pub sources: Text,
    /// File with the colour token CSS, relative to the spec. Optional: folio's neutral light and dark tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Interface strings. Optional.
    #[serde(default, skip_serializing_if = "Ui::is_default")]
    pub ui: Ui,
    /// The tabs, in order.
    pub tabs: Vec<Tab>,
    /// Show a search box in the header that finds text in every tab (needs script; `/` focuses it). Default off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub search: bool,
    /// Site mode (`folio build <dir> --site <out>`): where the page is published and what its head, menu and footer
    /// say. Optional; the offline `overview.html` ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<Site>,
    /// Settings of `folio check`. Optional: every key has a default.
    #[serde(default, skip_serializing_if = "CheckConfig::is_default")]
    pub check: CheckConfig,
}

/// The schema number of a spec that names none.
const fn default_schema() -> u32 {
    SCHEMA
}

/// Default page size budget of `folio check` (400 KiB).
pub const DEFAULT_MAX_BYTES: u64 = 400 * 1024;

/// Settings of `folio check` (the `check:` key of `overview.yaml`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckConfig {
    /// Text patterns the repo forbids in its sources (spelling, terms, internal ids): each a regular expression
    /// (look-around allowed) with the reason shown in the finding.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deny_patterns: Vec<DenyPattern>,
    /// Largest allowed page in bytes; `409600` (400 KiB) when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u64>,
}

impl CheckConfig {
    /// True when nothing is set (the key is then left out when written).
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.deny_patterns.is_empty() && self.max_bytes.is_none()
    }
}

/// One forbidden text pattern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DenyPattern {
    /// Regular expression, matched per line of each source (YAML comment lines are skipped).
    pub pattern: String,
    /// Why it is forbidden and what to write instead.
    pub why: String,
}

/// Everything `render` needs: the spec plus the files it names, already read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    /// The parsed spec.
    pub spec: Spec,
    /// Split Markdown per language.
    pub sources: BTreeMap<String, MdSource>,
    /// Colour token CSS.
    pub theme_css: String,
    /// Included fragments by id.
    pub fragments: BTreeMap<String, Fragment>,
    /// Where the page came from, for its version mark; empty when unknown.
    pub mark: crate::Mark,
}

impl Spec {
    /// Ids of every decision and question of the tabs, sorted and without repeats.
    #[must_use]
    pub fn item_ids(&self) -> std::collections::BTreeSet<String> {
        fn walk(blocks: &[Block], out: &mut std::collections::BTreeSet<String>) {
            for b in blocks {
                match b {
                    Block::Decisions(items) => out.extend(items.iter().map(|d| d.id.clone())),
                    Block::Questions(items) => out.extend(items.iter().map(|q| q.id.clone())),
                    _ => walk(b.children().unwrap_or_default(), out),
                }
            }
        }
        let mut ids = std::collections::BTreeSet::new();
        for tab in &self.tabs {
            walk(&tab.blocks, &mut ids);
        }
        ids
    }

    /// Ids of every fragment the tabs include, sorted and without repeats.
    #[must_use]
    pub fn included_fragments(&self) -> Vec<String> {
        fn walk(blocks: &[Block], out: &mut std::collections::BTreeSet<String>) {
            for b in blocks {
                match b {
                    Block::Include(inc) => {
                        out.insert(inc.id.clone());
                    }
                    _ => walk(b.children().unwrap_or_default(), out),
                }
            }
        }
        let mut ids = std::collections::BTreeSet::new();
        for tab in &self.tabs {
            walk(&tab.blocks, &mut ids);
        }
        ids.into_iter().collect()
    }

    /// The entries of the page's glossary block (empty when it has none).
    #[must_use]
    pub fn glossary_terms(&self) -> &[Term] {
        self.glossary().map_or(&[], |g| g.items.as_slice())
    }

    /// The page's glossary block, if it has one.
    #[must_use]
    pub fn glossary(&self) -> Option<&Glossary> {
        fn walk(blocks: &[Block]) -> Option<&Glossary> {
            blocks.iter().find_map(|b| match b {
                Block::Glossary(g) => Some(g),
                _ => walk(b.children().unwrap_or_default()),
            })
        }
        self.tabs.iter().find_map(|t| walk(&t.blocks))
    }

    /// Call `f` with every `glossary` block, in document order (the loader fills their items).
    ///
    /// # Errors
    ///
    /// The first error `f` returns; the blocks after it are not visited.
    pub fn glossaries_mut<E>(&mut self, f: &mut dyn FnMut(&mut Glossary) -> Result<(), E>) -> Result<(), E> {
        fn walk<E>(blocks: &mut [Block], f: &mut dyn FnMut(&mut Glossary) -> Result<(), E>) -> Result<(), E> {
            for b in blocks {
                match b {
                    Block::Glossary(g) => f(g)?,
                    other => walk(other.children_mut().unwrap_or_default(), f)?,
                }
            }
            Ok(())
        }
        for tab in &mut self.tabs {
            walk(&mut tab.blocks, f)?;
        }
        Ok(())
    }

    /// Call `f` with every `chart` block, in document order (the loader fills their rows and numbers them).
    ///
    /// # Errors
    ///
    /// The first error `f` returns; the blocks after it are not visited.
    pub fn charts_mut<E>(&mut self, f: &mut dyn FnMut(&mut Chart) -> Result<(), E>) -> Result<(), E> {
        fn walk<E>(blocks: &mut [Block], f: &mut dyn FnMut(&mut Chart) -> Result<(), E>) -> Result<(), E> {
            for b in blocks {
                match b {
                    Block::Chart(c) => f(c)?,
                    other => walk(other.children_mut().unwrap_or_default(), f)?,
                }
            }
            Ok(())
        }
        for tab in &mut self.tabs {
            walk(&mut tab.blocks, f)?;
        }
        Ok(())
    }

    /// Call `f` with every `diagram` block, in document order (the loader reads their files).
    ///
    /// # Errors
    ///
    /// The first error `f` returns; the blocks after it are not visited.
    pub fn diagrams_mut<E>(&mut self, f: &mut dyn FnMut(&mut Diagram) -> Result<(), E>) -> Result<(), E> {
        fn walk<E>(blocks: &mut [Block], f: &mut dyn FnMut(&mut Diagram) -> Result<(), E>) -> Result<(), E> {
            for b in blocks {
                match b {
                    Block::Diagram(d) => f(d)?,
                    other => walk(other.children_mut().unwrap_or_default(), f)?,
                }
            }
            Ok(())
        }
        for tab in &mut self.tabs {
            walk(&mut tab.blocks, f)?;
        }
        Ok(())
    }

    /// Call `f` with every `rules` block, in document order (the loader reads their exports).
    ///
    /// # Errors
    ///
    /// The first error `f` returns; the blocks after it are not visited.
    pub fn rules_mut<E>(&mut self, f: &mut dyn FnMut(&mut Rules) -> Result<(), E>) -> Result<(), E> {
        fn walk<E>(blocks: &mut [Block], f: &mut dyn FnMut(&mut Rules) -> Result<(), E>) -> Result<(), E> {
            for b in blocks {
                match b {
                    Block::Rules(r) => f(r)?,
                    other => walk(other.children_mut().unwrap_or_default(), f)?,
                }
            }
            Ok(())
        }
        for tab in &mut self.tabs {
            walk(&mut tab.blocks, f)?;
        }
        Ok(())
    }

    /// The `diagram` blocks, in document order (a split allows none; a level block may hold some).
    #[must_use]
    pub fn diagrams(&self) -> Vec<&Diagram> {
        fn walk<'a>(blocks: &'a [Block], out: &mut Vec<&'a Diagram>) {
            for b in blocks {
                match b {
                    Block::Diagram(d) => out.push(d),
                    _ => walk(b.children().unwrap_or_default(), out),
                }
            }
        }
        let mut out = Vec::new();
        for tab in &self.tabs {
            walk(&tab.blocks, &mut out);
        }
        out
    }

    /// Call `f` with every `features` block, in document order (the loader fills their items).
    ///
    /// # Errors
    ///
    /// The first error `f` returns; the blocks after it are not visited.
    pub fn features_mut<E>(&mut self, f: &mut dyn FnMut(&mut Features) -> Result<(), E>) -> Result<(), E> {
        fn walk<E>(blocks: &mut [Block], f: &mut dyn FnMut(&mut Features) -> Result<(), E>) -> Result<(), E> {
            for b in blocks {
                match b {
                    Block::Features(feat) => f(feat)?,
                    other => walk(other.children_mut().unwrap_or_default(), f)?,
                }
            }
            Ok(())
        }
        for tab in &mut self.tabs {
            walk(&mut tab.blocks, f)?;
        }
        Ok(())
    }
}
