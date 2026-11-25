# Changelog

## Unreleased

- Schema 1 (slice 2): the model derives a JSON Schema (schemars 1.x); `folio schema` prints it, committed as
  `schema/overview.schema.json` with a staleness test. `schema: 1` is required, unknown keys fail the load with file
  and key, a text missing a brand language fails with its path and the language, tab findings carry the tab id.

- Walking skeleton (slice 1): the workspace (`folio-core`, `folio-render`, `folio-load`, `folio`), the CLI
  `folio build <dir> [--check]`, the Mentalang fixture with four tabs, the outline test against the Python
  generator's page, the determinism test, CI (fmt, clippy, docs, tests, cargo-deny, budgets). Spec "schema 0" is
  provisional.
