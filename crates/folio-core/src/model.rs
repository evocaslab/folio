//! The data model read from `overview.yaml` (provisional "schema 0" of the walking skeleton).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The `overview.yaml` schema number this folio reads.
pub const SCHEMA: u32 = 1;

use crate::fragment::Fragment;
use crate::source::MdSource;

/// A text in every content language, keyed by language code.
pub type Text = BTreeMap<String, String>;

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
}

/// The two halves of the page wordmark (`Mental` + `ang`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Wordmark {
    /// The plain first part.
    pub lead: String,
    /// The accented tail.
    pub tail: String,
}

/// Strings of the page chrome. The interface labels are built into folio (en, uk, ru); a key given here overrides
/// them, which a content language without a built-in map needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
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
    /// First footer sentence.
    pub footer: Text,
    /// The command shown after the footer sentence.
    pub command: String,
    /// Second footer line.
    pub version: Text,
}

/// One part of a card: a heading with optional text and chips.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CardPart {
    /// The `h4` heading.
    pub heading: Text,
    /// Optional CSS class of the paragraph (`big`, `muted`).
    #[serde(default)]
    pub class: Option<String>,
    /// Optional paragraph.
    #[serde(default)]
    pub text: Option<Text>,
    /// Optional chip list.
    #[serde(default)]
    pub chips: Vec<Text>,
}

/// A card is a list of parts.
pub type Card = Vec<CardPart>;

/// A block of a tab panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Block {
    /// Render the inner blocks once per language, each in a `div data-l`.
    LangSplit(Vec<Self>),
    /// A heading with its text in every language as inline spans, or in the current language inside a split.
    Heading {
        /// Heading level, 2 to 6.
        level: u8,
        /// The text.
        text: Text,
    },
    /// The lead card: a heading and the introduction of the language's Markdown source. Only inside a split.
    Intro(Text),
    /// One numbered Markdown section of the language's source, as a heading and its body. Only inside a split.
    Section {
        /// Section number.
        n: u32,
        /// Heading level.
        level: u8,
    },
    /// Several numbered sections in order. Only inside a split.
    Sections {
        /// Section numbers.
        numbers: Vec<u32>,
        /// Heading level.
        level: u8,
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
}

/// The whole `overview.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Schema number; must be [`SCHEMA`].
    pub schema: u32,
    /// Product name, for accessible labels.
    pub name: String,
    /// The wordmark of the header.
    pub wordmark: Wordmark,
    /// Content languages, in switch order; the first is the page default.
    pub languages: Vec<Language>,
    /// Page title per language.
    pub title: Text,
    /// Tagline per language.
    pub tagline: Text,
    /// Markdown source file per language, relative to the spec.
    pub sources: BTreeMap<String, String>,
    /// File with the colour token CSS, relative to the spec.
    pub theme: String,
    /// Interface strings.
    pub ui: Ui,
    /// The tabs, in order.
    pub tabs: Vec<Tab>,
    /// Settings of `folio check`. Optional: every key has a default.
    #[serde(default, skip_serializing_if = "CheckConfig::is_default")]
    pub check: CheckConfig,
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
    /// Largest allowed page in bytes; [`DEFAULT_MAX_BYTES`] when absent.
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
                    Block::LangSplit(inner) => walk(inner, out),
                    _ => {}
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
                    Block::LangSplit(inner) => walk(inner, out),
                    _ => {}
                }
            }
        }
        let mut ids = std::collections::BTreeSet::new();
        for tab in &self.tabs {
            walk(&tab.blocks, &mut ids);
        }
        ids.into_iter().collect()
    }
}
