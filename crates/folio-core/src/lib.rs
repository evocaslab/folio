//! folio-core: the page model, Markdown source splitting, fragments and the checks.
//!
//! Pure: no file system, no clock, no environment. Every map in the model is a `BTreeMap`, so any walk over it is
//! sorted and the rendered page is the same bytes on every run.

pub mod check;
pub mod fragment;
pub mod model;
pub mod schema;
pub mod source;

pub use check::{Finding, validate};
pub use fragment::{
    FRAGMENT_VERSION, FontRef, Fragment, FragmentSection, Generator, Manifest, SourceRef, Tag, fragment_problems,
    is_sha256_hex, section_html, start_tags,
};
pub use model::{Block, Card, CardPart, Include, Input, Language, SCHEMA, Spec, Tab, Text, Ui, Wordmark};
pub use schema::json_schema;
pub use source::{MdSource, Section, SourceError, split_sections};
