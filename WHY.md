# Why folio

A project's purpose, brand, decisions and open questions tend to sit in separate files. folio builds them into one page
that opens from a file, and checks that the page and its sources follow the rules.

## What it holds to

- **Same bytes.** With `--reproducible` the same sources give the same page, so a committed page can be checked for
  staleness with `folio build --check`.
- **Offline.** No network at build time, and the overview page loads nothing from outside, so it works from `file://`.
- **Checked, not trusted.** The rules of a page are `folio check` codes.
- **Small.** One binary and no service.

## Sources you already have

For a small docs site the README itself can be the source, with no second copy of the docs to drift
([decision record](docs/decisions/D-261221-readme-as-source.md)).

## Compared with

Checked on 2026-12-31.

| Alternative | Best at | Pick it instead when |
| --- | --- | --- |
| [Pandoc](https://pandoc.org/MANUAL.html) | Converting between many formats; `--embed-resources` makes one standalone HTML file | You have a general document and need no overview spec or page rules |
| [Quarto](https://quarto.org/docs/output-formats/html-publishing.html) | Technical publishing with code output; `embed-resources: true` makes one HTML file | Your page holds plot output, papers or notebooks |
| [mdBook](https://rust-lang.github.io/mdBook/) | An online book of many pages from Markdown | You need chapters rather than one overview page |
| [Sphinx `singlehtml`](https://www.sphinx-doc.org/en/master/usage/builders/index.html) | A whole documentation tree as one HTML page | Your docs are already a Sphinx project |
| [Markdeep](https://casual-effects.com/markdeep/) | A plain-text file with diagrams that the browser renders, with no build or install | You want to write and open a note with no tool and no checks |

## When not to use it

- You want a multi-page documentation system: site mode writes one page of content from the same spec.
- You need a settled spec format: `overview.yaml` is still provisional.

## Sources

Opened on 2026-12-31: the pages linked in the table and the
[mdBook README](https://github.com/rust-lang/mdBook). Only these were compared; other tools exist.
