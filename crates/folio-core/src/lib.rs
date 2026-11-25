//! folio-core: the page model, Markdown source splitting and the checks.
//!
//! Pure: no file system, no clock, no environment. Every map in the model is a `BTreeMap`, so any walk over it is
//! sorted and the rendered page is the same bytes on every run.

pub mod check;
pub mod model;
pub mod source;

pub use check::{Finding, validate};
pub use model::{Block, Card, CardPart, Input, Language, Spec, Tab, Text, Ui, Wordmark};
pub use source::{MdSource, Section, SourceError, split_sections};
