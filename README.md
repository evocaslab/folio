# folio

A small Rust tool that builds one self-contained overview page from YAML and Markdown sources: one binary, no network,
the same bytes every run.

Status: walking skeleton (slice 1). The spec format (`overview.yaml`, "schema 0") is provisional.

## Use

```bash
cargo run -- build fixtures/mentalang          # writes fixtures/mentalang/overview.html
cargo run -- build --check fixtures/mentalang  # exit 1 when the committed page is stale
```

## Layout

- `crates/folio-core`: the data model, section splitting, validation. Pure: no file system, clock or environment.
- `crates/folio-render`: HTML from the model (askama templates, `pulldown-cmark`, embedded `page.css` / `page.js`).
  Table body cells carry their column head as `data-label` (stacked cells on narrow screens). The interface text of
  the page chrome (skip link, tab list, language, theme and print labels) is built in, one key map per language in
  `assets/ui.{en,uk,ru}.yaml`; `ui:` in `overview.yaml` may override a key, and a content language without a map
  falls back to English.
- `crates/folio-load`: the only crate that reads files (bounded reads, no paths outside the folder).
- `crates/folio`: the `folio` command.
- `fixtures/mentalang`: the first fixture, with `oracle/overview.html` (the Python generator's page, kept as the
  reference for the outline test).

## Gate

`just check`: fmt, clippy (`-D warnings`), docs, tests, cargo-deny, and the fixture page is current. CI runs the same
steps plus `scripts/budgets.sh --enforce`.

## Budgets

Measured with `just budgets` (`scripts/budgets.sh`) on the dev machine, 2026-11-24, slice 1:

| Budget | Limit | Measured |
| --- | --- | --- |
| Release binary, stripped (lto, codegen-units=1, strip) | 8 MB | 2486 KB |
| Clean release build | 90 s | 23 s |
| `cargo check` after an edit | 10 s | 1 s (after a warm-up check, touching `folio-core`) |
| Mentalang page | 400 KB | 75 KB |

The page size is also a test (`page_stays_within_its_size_budget`); CI enforces all four.

## Tests

- `outline_equals_the_python_generators_page`: the normalised outline (landmarks, tab and panel ids and order, heading
  levels and texts per language) of the fixture output equals the oracle's.
- `two_builds_give_the_same_bytes`, `committed_fixture_output_is_current`, and checks that the page holds no network
  references or external resources.
- Page goldens (`crates/folio/tests/page.rs`, insta): the fixture page's head and body, one block element per line, in
  `crates/folio/tests/snapshots/`. A text change fails the test with a line diff; after checking it, accept it with
  `INSTA_UPDATE=always cargo test -p folio --test page` (or `cargo insta review`) and commit the snapshot.
- `ui::tests::every_language_has_exactly_the_keys`: fails when an interface key is missing (or unknown) in en, uk or
  ru.
