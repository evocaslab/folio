//! folio-core: the page model, Markdown source splitting, fragments and the checks.
//!
//! Pure: no file system, no clock, no environment. Every map in the model is a `BTreeMap`, so any walk over it is
//! sorted and the rendered page is the same bytes on every run.

pub mod catalogue;
pub mod chart;
pub mod check;
pub mod diagram;
pub mod fields;
pub mod fragment;
pub mod glossary;
pub mod i18n;
pub mod icons;
pub mod items;
pub mod mark;
pub mod model;
pub mod reader;
pub mod reference;
pub mod rules;
pub mod scaffold;
pub mod schema;
pub mod source;
pub mod theme;
pub mod theme_check;
pub mod urls;

pub use catalogue::{
    Autofix, Basis, BasisKind, CATALOGUE_SCHEMA_ID, Catalogue, CatalogueError, CatalogueRule, OutsideCheck,
    RuleExample, RuleSkip, parse_catalogue,
};
pub use chart::{AxisType, CHART_POINT_BUDGET, Chart, ChartAxis, ChartData, ChartKind, ChartReference, Row};
pub use check::{CONTRACT, Finding, validate};
pub use diagram::{
    ATLAS_PAGE_SCRIPT, ATLAS_STYLE, CleanDiagram, Diagram, clean_svg, clean_svg_linked, diagram_anchor, view_of,
};
pub use fields::field_findings;
pub use fragment::{
    FRAGMENT_VERSION, FontRef, FontWeight, Fragment, FragmentSection, Generator, Manifest, SourceRef, Tag,
    fragment_problems, is_sha256_hex, section_html, start_tags,
};
pub use items::{item_findings, item_refs};
pub use mark::{MARK_SCHEMA, Mark, utc_time};
pub use model::Analytics;
pub use model::{
    Block, Card, CardPart, CheckConfig, Chip, ChipState, DEFAULT_MAX_BYTES, Decision, DecisionStatus, DenyPattern,
    FEATURES_SCHEMA, Feature, FeatureStatus, Features, Glossary, Include, Input, LangStatus, Language, Matches,
    Question, QuestionStatus, Rules, SCHEMA, SCHEMA_I18N, SOURCE_LANG, Site, SiteHome, SiteLink, Spec, Start,
    StatusChip, Tab, Term, Text, Ui, Wordmark,
};
pub use reference::{EXAMPLE_MARKDOWN, EXAMPLES, Example, Place, block_kinds, example_page, reference_markdown};
pub use rules::{deny_findings, page_findings, site_findings, tab_findings};
pub use scaffold::{INIT_LANGUAGES, scaffold};
pub use schema::json_schema;
pub use source::{MdSource, Section, SourceError, split_sections};
pub use theme::DEFAULT_THEME;
pub use theme_check::{THEME_TOKENS, theme_findings};
