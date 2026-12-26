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
/// A `## ` line inside a fenced code block (a README's shell example) is not a heading. A source whose `##` headings
/// carry no number at all, such as a README, is numbered by position: the first is 1, the second 2.
///
/// # Errors
///
/// A `##` heading without a leading `N.` number in a source that numbers some, or a repeated number.
pub fn split_sections(text: &str) -> Result<MdSource, SourceError> {
    let mut parts: Vec<&str> = Vec::new();
    let mut start = 0;
    let mut fence: Option<(char, usize)> = None;
    for (idx, line) in line_offsets(text) {
        step_fence(&mut fence, line);
        if fence.is_none() && line.starts_with("## ") {
            parts.push(text.get(start..idx).unwrap_or_default());
            start = idx + 3;
        }
    }
    parts.push(text.get(start..).unwrap_or_default());

    let first = parts.first().copied().unwrap_or_default().trim_start();
    let intro = if first.starts_with("# ") {
        first.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        first
    };
    let intro = intro.trim().to_owned();
    let head_of = |part: &str| {
        part.split_once('\n')
            .map_or_else(|| part.to_owned(), |(h, _)| h.to_owned())
    };
    let by_position = parts.iter().skip(1).all(|part| parse_number(&head_of(part)).is_none());
    let mut sections = BTreeMap::new();
    for (position, part) in (1_u32..).zip(parts.iter().skip(1)) {
        let (head, body) = part.split_once('\n').unwrap_or((part, ""));
        let (number, title) = if by_position {
            (position, head.trim())
        } else {
            parse_number(head).ok_or_else(|| SourceError::UnnumberedHeading(head.to_owned()))?
        };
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

/// Open or close the fence (its character and length) that `line` opens or closes.
pub(crate) fn step_fence(fence: &mut Option<(char, usize)>, line: &str) {
    match (*fence, fence_marker(line)) {
        // a backtick in the info string makes it inline code, not a fence
        (None, Some((c, n, info))) if !(c == '`' && info.contains('`')) => *fence = Some((c, n)),
        (Some((open, len)), Some((c, n, info))) if c == open && n >= len && info.trim().is_empty() => *fence = None,
        _ => {}
    }
}

/// The fence a line is (CommonMark): three or more backticks or tildes, with the text after them.
fn fence_marker(line: &str) -> Option<(char, usize, &str)> {
    let line = line.trim_start();
    let c = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let rest = line.trim_start_matches(c);
    let n = line.len() - rest.len();
    (n >= 3).then_some((c, n, rest))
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
    fn an_unnumbered_heading_among_numbered_ones_fails() {
        let err = split_sections("# T\n\n## 1. Yes\na\n\n## Nope\nx\n").unwrap_err();
        assert_eq!(err, SourceError::UnnumberedHeading("Nope".to_owned()));
    }

    #[test]
    fn a_readme_without_numbers_is_numbered_by_position_and_fences_hide_headings() {
        let md = "# T\n\nIntro.\n\n## Install\n```bash\n## not a heading\ncargo install x\n```\n\n## Use\nrun it\n";
        let s = split_sections(md).unwrap();
        assert_eq!(s.intro, "Intro.");
        assert_eq!(s.sections.len(), 2);
        assert_eq!(s.sections[&1].heading, "Install");
        assert!(s.sections[&1].body.contains("## not a heading"));
        assert_eq!(s.sections[&2].heading, "Use");
    }

    #[test]
    fn a_fence_closes_only_on_its_own_length_and_inline_backticks_open_none() {
        let md = "# T\n\n## A\n````md\n```bash\n## inside\n```\n````\n```x``` is inline\n\n## B\nb\n";
        let s = split_sections(md).unwrap();
        assert_eq!(s.sections.len(), 2);
        assert!(s.sections[&1].body.contains("## inside"));
        assert_eq!(s.sections[&2].heading, "B");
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

    #[test]
    fn only_the_title_line_leaves_the_introduction() {
        let intro = |text: &str| split_sections(text).unwrap().intro;
        assert_eq!(intro("Intro line.\n\n## 1. One\nBody.\n"), "Intro line.");
        assert_eq!(intro("\n# Title\n\nIntro.\n\n## 1. One\nBody.\n"), "Intro.");
        assert_eq!(intro("# Title\n\n## 1. One\nBody.\n"), "");
    }
}
