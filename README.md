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
| `cargo check` after an edit | 10 s | 8 s (in a clean target dir, so it includes compiling dependencies) |
| Mentalang page | 400 KB | 75 KB |

The page size is also a test (`page_stays_within_its_size_budget`); CI enforces all four.

## Tests

- `outline_equals_the_python_generators_page`: the normalised outline (landmarks, tab and panel ids and order, heading
  levels and texts per language) of the fixture output equals the oracle's.
- `two_builds_give_the_same_bytes`, `committed_fixture_output_is_current`, and checks that the page holds no network
  references or external resources.
