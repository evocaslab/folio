# Contributing

Open an issue or a pull request against `main`. The rules for changes are in [AGENTS.md](AGENTS.md); `just check`
must pass. A user-visible change adds a line to [CHANGELOG.md](CHANGELOG.md) in the same commit.

A contribution you submit for inclusion is dual licensed `MIT OR Apache-2.0` (documentation: CC BY 4.0), as the
Apache-2.0 license defines it, without any additional terms or conditions.

Every commit of an outside contribution carries a `Signed-off-by` line (`git commit --signoff`): with it you certify
the [Developer Certificate of Origin 1.1](https://developercertificate.org/). There is no contributor agreement.

## Layout

- `crates/folio-core`: the data model, section splitting, validation and the `folio check` rules (`rules.rs`). Pure:
  no file system, clock or environment.
- `crates/folio-render`: HTML from the model (askama templates, `pulldown-cmark`, embedded `page.css` / `page.js` and
  the vendored UI kit in `assets/ui/`).
  Table body cells carry their column head as `data-label` (stacked cells on narrow screens). The interface text of
  the page chrome (skip link, tab list, language, theme and print labels) is built in, one key map per language in
  `assets/ui.{en,uk,ru}.yaml`; `ui:` in `overview.yaml` may override a key, and a content language without a map
  falls back to English.
- `crates/folio-load`: the only crate that reads files (bounded reads, no paths outside the folder).
- `crates/folio-units`: the translation-unit file format and its staleness hash, published for other tools.
- `crates/folio`: the `folio` command.

The packages are named `evocaslab-folio`, `evocaslab-folio-units`, `evocaslab-folio-core`, `evocaslab-folio-render` and
`evocaslab-folio-load` (`cargo test -p evocaslab-folio-core`); the Rust imports keep the short names (`folio_core`, ...).
- The first fixture (schema 2) has an `oracle/overview.html` (the Python generator's page, kept as the
  reference for the outline test). `fixtures/minimal` is the smallest page, the one to copy.

## Gate

`just check`: fmt, clippy (`-D warnings`), docs, tests, cargo-deny, the fixture pages are current and pass
`folio check`, and the committed fixture diagrams equal a fresh Atlas render (`scripts/diagrams-current.sh`; needs
Atlas v0.2.0 on PATH, see [needs.yaml](needs.yaml)). CI runs the same steps plus `scripts/budgets.sh --enforce`, and the browser tests as a second job;
a nightly workflow runs them again once a day. Run `prek install` once per clone for the commit hooks.

## Budgets

Measured with `just budgets` (`scripts/budgets.sh`) on the dev machine, 2026-12-16, with the shared UI kit and the
version mark (which added 15214 bytes to the largest fixture page: 105906 to 121120 bytes):

| Budget | Limit | Measured |
| --- | --- | --- |
| Release binary, stripped (lto, codegen-units=1, strip) | 8 MB | 7448 KB (2026-12-25, `panic = "abort"`) |
| Clean release build | 90 s | 48 s |
| `cargo check` after an edit | 10 s | 1 s (after a warm-up check, touching `folio-core`) |
| Largest fixture page | 400 KB | 118 KB |

The page size is also a test (`page_stays_within_its_size_budget`); CI enforces all four.

A first clean build over 90 s is measured once more, clean again, and the better time counts: hosted runners differ
in speed (evocaslab/folio#62). Two misses do not fail yet, because they may measure the machine:

- A branch that changes no build input (`crates/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/`) passes.
- Otherwise the merge base with `origin/main` (on `main`: the previous commit) is built twice on the same machine,
  into its own target folder. The budget fails only when the branch is more than 15 % slower. Both times are printed.
- With no base to compare with (no history, or the base does not build), the 90 s limit fails as it is.

A pass over 90 s prints `WARN`. `crates/folio/tests/budgets.rs` tests this with a fake `cargo` and clock.

## Tests

- `outline_equals_the_python_generators_page`: the normalised outline (landmarks, tab and panel ids and order, heading
  levels and texts per language) of the fixture output equals the oracle's, apart from two listed accessibility fixes
  (the wordmark is the page's `h1`; the lead card heading is an `h3`).
- Browser tests (`tests/browser/`, Playwright with `@axe-core/playwright`; CI job `browser`, locally `just browser`):
  every committed `fixtures/*/overview.html`, opened from `file://`, in light and dark, every language and tab: nothing
  reaches past 320 CSS px (WCAG 2.2 1.4.10; a box that scrolls on its own is allowed), axe with the WCAG 2.0 to 2.2 A
  and AA tags plus best-practice reports zero violations, the tabs follow the keyboard pattern (Left, Right, Home, End, one
  tab in the Tab order), print media shows every panel, and the console has no errors. A negative test makes a pill
  chip unable to wrap and expects the reflow check to name it. Filter and sort are tested with script (rows, facets,
  count, keyboard sort with `aria-sort`, language switch, print, 320 px and axe in both themes) and without it (the
  plain tables and lists, no controls). Node and pnpm are needed only for these tests.
- `two_builds_give_the_same_bytes`, `committed_fixture_output_is_current`, and checks that the page holds no network
  references or external resources.
- Page goldens (`crates/folio/tests/page.rs`, insta): the fixture page's head and body, one block element per line, in
  `crates/folio/tests/snapshots/`. A text change fails the test with a line diff; after checking it, accept it with
  `INSTA_UPDATE=always cargo test -p evocaslab-folio --test page` (or `cargo insta review`) and commit the snapshot.
- `ui::tests::every_language_has_exactly_the_keys`: fails when an interface key is missing (or unknown) in en, uk or
  ru.
