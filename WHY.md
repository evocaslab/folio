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

## When not to use it

- You want a multi-page documentation system: site mode writes one page of content from the same spec.
- You need a settled spec format: `overview.yaml` is still provisional.
