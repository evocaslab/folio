---
id: D-261221-readme-as-source
status: accepted
date: 2026-12-21
reopen_when: a site needs a source that is not one Markdown file, or a README convention breaks the numbering rule
---

# A docs site is built from the README itself

## Context

Site mode (B-261210-folio-site-mode) turns a docs spec into a static site. The project's docs already live in a
README with `##` headings. folio's sources used to need numbered headings (`## 1. Title`) so that a spec can point at
a section by number.

## Drivers

- The smallest way: no second copy of the docs, no new source format.
- The README stays readable on GitHub as it is.
- The same input gives the same bytes.

## Considered options

| Option | Fits the drivers | Cost | Hard to undo | Evidence |
| --- | --- | --- | --- | --- |
| **The README is the source: unnumbered `##` headings are numbered by position** (chosen) | yes | one rule in `split_sections`; a mix of numbered and unnumbered headings still fails | no | `source.rs` unit test `a_readme_without_numbers_is_numbered_by_position_and_fences_hide_headings`; `fixtures/site` |
| A separate site source folder | no: two copies drift | a sync step | no | - |
| A new front-matter format per page | no: new format to learn | parser and schema | yes | - |

## Decision

In the context of building a project's docs site, facing docs that already live in a README with unnumbered `##`
headings, we chose to number those headings by position and use the README as the source, over a separate site folder or
a new page format, to keep one copy that still reads well on GitHub, accepting that a spec points at a section by its
position, so adding or moving a section means updating the spec.

## Consequences

- A `##` line inside a fenced code block is never a heading (a shell comment in a command block stays text).
- The spec's `sources:` stay inside the page folder.
- Charts and diagrams carry inline `style=` and are refused in a site (documented limit). Since lifted: their styles
  go to `site.css` and charts are static there.
