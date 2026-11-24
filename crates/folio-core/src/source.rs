//! Splitting a Markdown source into its introduction and numbered `## N. Title` sections.

use std::collections::BTreeMap;

/// One numbered section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Heading text without the number.
    pub heading: String,
    /// Body Markdown.
    pub body: String,
}

/// A split Markdown source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdSource {
    /// Markdown between the H1 and the first `##`.
    pub intro: String,
    /// Sections by number.
    pub sections: BTreeMap<u32, Section>,
}

/// Why a source could not be split.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SourceError {
    /// A `##` heading has no leading number.
    #[error("section heading without a number: {0:?}")]
    UnnumberedHeading(String),
    /// Two sections carry the same number.
    #[error("section number {0} appears twice")]
    DuplicateNumber(u32),
}

/// Split Markdown at its `## ` lines (the text before the first one is the introduction, minus the H1 line).
///
/// A `## ` inside a fenced code block is not special-cased: sources are overview documents, not READMEs.
///
/// # Errors
///
/// A `##` heading without a leading `N.` number, or a repeated number.
pub fn split_sections(text: &str) -> Result<MdSource, SourceError> {
    let mut parts: Vec<&str> = Vec::new();
    let mut start = 0;
    for (idx, line) in line_offsets(text) {
        if line.starts_with("## ") {
            parts.push(text.get(start..idx).unwrap_or_default());
            start = idx + 3;
        }
    }
    parts.push(text.get(start..).unwrap_or_default());

    let first = parts.first().copied().unwrap_or_default();
    let intro = first.split_once('\n').map_or("", |(_, rest)| rest).trim().to_owned();
    let mut sections = BTreeMap::new();
    for part in parts.iter().skip(1) {
        let (head, body) = part.split_once('\n').unwrap_or((part, ""));
        let (number, title) = parse_number(head).ok_or_else(|| SourceError::UnnumberedHeading(head.to_owned()))?;
        let section = Section {
            heading: title.to_owned(),
            body: body.trim().to_owned(),
        };
        if sections.insert(number, section).is_some() {
            return Err(SourceError::DuplicateNumber(number));
        }
    }
    Ok(MdSource { intro, sections })
}

/// Byte offset and text of every line (without the newline).
fn line_offsets(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    text.split('\n').map(move |line| {
        let at = offset;
        offset += line.len() + 1;
        (at, line)
    })
}

/// Parse `12. Title` into `(12, "Title")`.
fn parse_number(head: &str) -> Option<(u32, &str)> {
    let (num, rest) = head.split_once('.')?;
    let n: u32 = num.trim().parse().ok()?;
    Some((n, rest.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_intro_and_sections() {
        let md = "# Title\n\nIntro line.\n\n## 1. First\nbody one\n\n## 2. Second\nbody two\n";
        let s = split_sections(md).unwrap();
        assert_eq!(s.intro, "Intro line.");
        assert_eq!(s.sections.len(), 2);
        assert_eq!(s.sections[&1].heading, "First");
        assert_eq!(s.sections[&2].body, "body two");
    }

    #[test]
    fn unnumbered_heading_fails() {
        let err = split_sections("# T\n\n## Nope\nx\n").unwrap_err();
        assert_eq!(err, SourceError::UnnumberedHeading("Nope".to_owned()));
    }

    #[test]
    fn duplicate_number_fails() {
        let err = split_sections("# T\n\n## 1. A\n\n## 1. B\n").unwrap_err();
        assert_eq!(err, SourceError::DuplicateNumber(1));
    }

    #[test]
    fn cyrillic_text_is_split_on_char_boundaries() {
        let s = split_sections("# Т\n\nВступ\n\n## 1. Що це\nтекст\n").unwrap();
        assert_eq!(s.sections[&1].heading, "Що це");
    }
}
