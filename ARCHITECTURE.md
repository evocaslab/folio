# Architecture of folio

Reviewed against the code on 2026-11-26.

## Context

A maintainer (or an AI agent working for one) keeps a repo's overview as sources: `overview.yaml` plus Markdown files,
translation units and pre-rendered fragments (a brand kit from brandforge). `folio build` turns that folder into one
`overview.html` that opens offline from `file://`; `folio check` tells whether the sources and the committed page
follow the rules. Nothing else is called: no network, no clock, no environment.

```mermaid
flowchart LR
    maint["Maintainer or agent"] -->|edits| src["Page folder<br/>overview.yaml, *.md,<br/>i18n/, *.fragment.*"]
    brandforge["brandforge"] -->|writes fragments| src
    features["HQ docs-features<br/>(features.json)"] -->|writes| src
    src --> folio["folio CLI"]
    folio -->|build| page["overview.html<br/>(one file, offline)"]
    folio -->|check| findings["findings<br/>(text or JSON Lines)"]
    page --> reader["Reader in a browser"]
```

## Containers

One binary, five crates (HQ `practices/rust-service.md`):

```mermaid
flowchart LR
    cli["folio<br/>(CLI wiring)"] --> load["folio-load<br/>(file system)"]
    cli --> render["folio-render<br/>(HTML, pure)"]
    cli --> core["folio-core<br/>(model, rules, pure)"]
    load --> core
    render --> core
    core --> units["folio-units<br/>(unit files, pure)"]
```

- `crates/folio-core`: the model read from `overview.yaml` (`model.rs`), its JSON Schema (`schema.rs`), Markdown
  section splitting (`source.rs`), fragments (`fragment.rs`), translation units (`i18n.rs`), the spec contract
  (`check.rs`), a checker's `rule-catalogue/1` export (`catalogue.rs`) and the `folio check` rules (`rules.rs`,
  `items.rs`). No I/O.
- `crates/folio-units`: the unit file format, the hash of the English text and the staleness test, published on their
  own so that other tools can read unit files without the model; `folio-core` re-exports them. No I/O.
- `crates/folio-load`: the only crate that reads or writes files. Bounded reads, every path stays inside the page
  folder, a fragment or font whose hash differs from its manifest fails the load.
- `crates/folio-render`: HTML from a loaded `Input`: askama templates, `pulldown-cmark` (raw HTML escaped), embedded
  CSS, JS, icons and interface text (`assets/ui.<lang>.yaml`), and the shared UI kit's framework-free layer vendored at
  a pinned tag (`assets/ui/`, `scripts/ui-vendor.sh`). No I/O.
- `crates/folio`: the `folio` command (`build`, `check`, `schema`, `i18n`, `agent-help`).

## Flows

`folio build <dir>`: load (folio-load) -> validate (folio-core; findings go to stderr, exit 1) -> render
(folio-render) -> write `overview.html`. With `--check` it compares instead of writing. The load also reads the spec's
hash and, in a git checkout, the origin and commit for the page's `folio.page/1` mark.

`folio check <dir>`: load -> spec contract -> deny patterns, item and i18n rules over the source texts -> render ->
page rules (ids, links, network references, size) -> compare with the committed page. Every failure, a load error
included, becomes a finding, so the JSON stream is complete.

## Invariants

- Same input, same bytes: every map in the model is a `BTreeMap`, walks are sorted, LF endings; the only time in the
  output is the mark's build time, which `--reproducible` leaves out (`two_builds_give_the_same_bytes`,
  `renders_the_same_bytes_twice`).
- No network at build or run time: `deny.toml` bans HTTP client crates; the page holds no network reference outside a
  link (`network-ref` rule).
- Only `folio-load` touches the file system; `folio-units`, `folio-core` and `folio-render` stay pure.
- The committed JSON Schema equals `folio schema` (`committed_schema_equals_folio_schema`).

## Where to start reading

- `crates/folio/src/main.rs`: the commands and how a check collects findings.
- `crates/folio-core/src/model.rs`: what `overview.yaml` may contain.
- `crates/folio-render/src/lib.rs`: how a page is put together.
- `fixtures/zorblat` (schema 2) and `fixtures/composite` (schema 1 with fragments): the two reference pages.
