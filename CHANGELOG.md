# Changelog

## Unreleased

- Fixed: `i18n update` no longer shows a deleted section's translation as the old text of the section that took its
  number; a theme colour that names a variable with capital letters in `var()` is checked again; a row with a blank or
  unreadable number or time `x` no longer lets a lone axis `min` or `max` pass.
- Fixed: printing a `--site` page drew every chart twice; a lone axis `min` or `max` beyond every plotted row is now
  refused also when skipped rows reach it; `i18n update` no longer moves the translation of `title` onto `tagline`.
- Fixed: a raw-text end tag with an attribute holding another raw-text tag (such as `</style x="<textarea>">`) no
  longer hides following markup from HTML tag scanning, and site-mode footer links (`<nav class="site-links">`) now
  carry an accessible `aria-label` (new interface key `footer-links` in en, uk, ru).
- The `diagram` block takes pictures rendered by Atlas v0.2.0, and its refusal names that release. Render
  pictures made by an older Atlas again.
- The spec reference gives the schema numbers and the default page size as values, and `agent-help` and the skill no
  longer say that a site refuses charts and diagrams.
- `check` and `build --check` now exit 2, not 1, when they could not check: the page folder or `overview.yaml` is
  missing, a file cannot be read, or the `--site` folder of `check` is missing; so does `check --reader` without a
  usable page and baseline. Findings stay exit 1. `check` prints "could not check" for it; the `load` line stays.
- A page's header has an Appearance fold: strong contrast (quiet text and lines take the ink, in diagrams too), font
  size, reduced motion and reset, remembered by the browser and shared with other pages of the UI kit (v0.83.1). The
  page text now follows the browser's font size.
- A line chart with several series names each line at its right end, where the name fits (from the kit, v0.83.1).
- A blank cell in chart data is now a missing value, not a zero.
- New library crate `evocaslab-folio-units`: read a translation unit file and tell which translations are stale,
  without the rest of folio. `folio_core::i18n` re-exports it.
- Fixed: a fragment whose `<img>` holds its picture in the address (`data:image/…`, as brandforge writes logos) was
  refused as an unsafe URL. Links and other elements still refuse `data:`.
- Fixed: a write that was stopped or failed (a full disk) could leave `overview.yaml`, a translation file or a built
  page half written. They are now written beside the old file and renamed into place.
- A folder that is not writable is named in the error, with what to do.
- Fixed: `folio build --site` refused a page with a chart or a diagram. On a site their styles now come from the
  stylesheet, and a chart is the static drawing with its data table, without zoom or hover.
- Fixed: `[[...]]` in code is left as written; a source named `spec.md` no longer shares a translation file with the
  spec (its units are now `i18n/<lang>/spec-md.yaml`); `i18n update` keeps a translated `title` or `tagline` whose old
  text another entry now has; a `## ` heading starts its own unit without a blank line before it; an introduction
  without a `# ` title keeps its first line; an included section is no longer cut at a `<section-*>` tag or a
  commented `</section>`; a reading-view line in brackets is no longer read back as a language.

- A fragment with `<svg>` or `<math>` may no longer hold `<![CDATA[`, or `<` inside `<style>`, `<title>` or another
  text element: a browser reads those as markup there, so a check could miss it. `<noscript>` is refused in any
  fragment (B-261225-apps-review-leftovers).
- A fragment is checked as a browser reads it: markup after a comment closed by `--!>`, after `<!x>` or `<?x>`, or after
  an end tag with `<` or `>` in an attribute is no longer skipped (B-261225-apps-review-leftovers).
- Reader view: a link in several languages keeps its address in each, and an icon-only link no longer gives its
  address to the text before it. Write a baseline again for a page with such links (the skip link of every page is
  one) (B-261225-apps-fix-reviewed-bugs).
- `folio check` also finds a network address in another attribute of a link or behind `<code>` written in a stylesheet
  or script, reads features files for `deny_patterns`, no longer reads `D-1`/`Q-1` in chart data and diagram drawings
  as item references, and refuses a lone chart `min` or `max` that lies beyond the data (the axis came out as `NaN`)
  (B-261225-apps-fix-reviewed-bugs).
- Fixed: a chip written as a text per language was refused; `site.home.label` was left out of the translation units;
  `i18n import` took the English of a features file as a translation; inline triple backticks or a longer fence split
  Markdown units wrongly; a language other than `en`, `uk` or `ru` showed beside the chosen one; a glossary term with
  an apostrophe was never linked in Markdown (B-261225-apps-fix-reviewed-bugs).

- Harden builds of pages from other authors. Folio rejects unsafe links, identifiers, CSS and symlinked sources,
  skips Git status when filters are configured, and bounds reader and theme processing
  (B-261225-folio-untrusted-page-content).
- The release binary is about 0.7 MB smaller. An internal crash (a panic) now aborts the process (exit 134 on Linux)
  instead of exiting 101 (B-261225-folio-binary-budget-full).
- A logo (a letter mark in the family colours), favicon and icon files, built from `brand/brand.yaml`.
- A `rules: {from: rules.json}` block builds a checker's rules reference from its `rule-catalogue/1` export: an index,
  one anchor per rule id (`#rule-<id>`), a fix badge, the examples, and rules that are off with their reason. A changed
  export makes the page stale; an export folio does not understand fails the build
  (B-261224-checker-rules-and-fixes-one-shape).
- Site mode: the new `site.source` key (an `https://` base ending in `/`) makes the Markdown's relative links, such
  as `docs/usage.md`, point at the sources online; before, they answered 404 on the published site.
- Site mode: every `h2` and `h3` has a link to itself, the header has a share button, and the new `site.home` key
  (label, `https://` address, optional same-host mark) draws a breadcrumb back to the parent site.
- Reader view: `folio reader <page.html>` prints a page's headings, text and links in reading order per language;
  `folio reader --write <baseline>` saves a small baseline (a SHA-256 and a length per language), and
  `folio check --reader <baseline> <page>` exits 1 with a line diff when the reading text changed and 0 when only
  markup or style did, so a refactor can prove "no reader change" (B-261127-folio-reader-view-baseline).
- YAML is read by serde-saphyr 3: a quoted or block scalar is now a string, so a numeric or boolean key written as
  `level: "2"` is refused (write `level: 2`), and `!int`-style tags are application tags (use `!!int`).
- Diagrams are linked with the text: `[the API](#containers/api)` pins that box and lights its path, a box's tooltip
  lists the sections that link to it, a box whose inside view is on the page is a link to it, and the page search finds
  box names (B-261205-folio-diagram-links).

## 0.1.0 (2026-12-23)

- A card chip can say a state, `{state: ok|warn|todo|blocked|unknown, text}`; `folio check` warns (`tab-order`) when the
  fixed tabs are not first and in order or there is a `files` tab; the browser's find in page opens a hidden tab; Up and
  Down no longer switch tabs. Committed pages need a rebuild (B-261219-folio-overview-standard-gaps).
- The page's `style-src` lists a hash per `<style>` element, without `'unsafe-inline'`; `style=` attributes stay allowed
  by `style-src-attr` (see README). Committed pages need a rebuild. In a shallow clone, `folio build` records no commit
  rather than the one where the history is cut, which may not have changed the sources
  (B-261216-folio-mark-and-csp-leftovers).
- Section folds and contents: `section` and `sections` blocks render as `<details>` with the heading in the
  `<summary>`, open in the markup; `start: closed` makes the script close one. A link or search hit opens a fold and
  its parents, toggling keeps its id in the address, print opens every fold and restores them. Each tab gets collapse
  all / expand all, the tab bar gets "show all tabs" and "print this tab" (all hidden without script), and
  `contents: true` on a tab lists its section headings (B-261127-folio-folds-and-contents).
- Site mode: `folio build <dir> --site <out>` writes a docs site (`index.html`, `site.css`, `site.js`, `404.html`,
  `favicon.svg`, `llms.txt`, `sitemap.xml`) with no inline style or script and a CSP of `'self'`; `folio check <dir>
  --site <out>` fails an inline style or script, an outside host and a stale file (rules `site-inline-style`,
  `site-inline-script`, `site-external`, `site-csp`, `site-file`). The `site:` key holds url, description, menu, footer
  and an optional Cloudflare Web Analytics token; menu entries, headings and tabs take a named `icon`; a README with
  unnumbered `##` headings is a valid source. The default `overview.html` is unchanged
  (B-261210-folio-site-mode).
- A docs site with no decision or question no longer reports a `D-1` or `Q-1` in its README as
  `text-ref-unresolved`. folio's own docs page is now built by site mode (B-261210-docs-page-folio).
- `folio init <dir> [--lang en,uk,ru] [--name N]` writes a passing page folder (the four standard tabs, `OVERVIEW.md`
  sections 1 to 3, one example decision and question), builds it and prints the `build --check` and `check` lines;
  it refuses a folder that is not empty. `folio schema --markdown` prints the spec reference, committed as
  `docs/spec.md`: every key and block kind with a minimal example, the icon names and the theme tokens; a test builds
  each example and fails when a block kind has none (B-261127-folio-init-and-reference).

- The four crates are publishable: a version tag publishes them to crates.io in dependency order, so that
  `cargo install evocaslab-folio` works from the first tag on (B-261214-tools-crates-publish-order).

- The command also ships as `evocaslab-folio`, and `folio --version` names the package (B-261123-tool-name-prefix).

- Reading levels: `plain:` and `scientific:` blocks hold the two levels of a text, and a page that has them gets a
  Plain / Scientific switch beside the language switch (plain by default, remembered, `#level-scientific` in a link).
  Without script both show (B-261216-folio-level-switch).

- Fragment fonts take an optional `unicode_range` (subset files of one weight no longer override each other) and a
  weight range such as `"100 900"` for a variable font (B-261126-folio-fragment-font-unicode-range).

- `folio check` checks the theme: `theme-token` fails a theme that leaves a page colour variable without a light or
  dark value, and `theme-contrast` a text pair below 4.5:1 (B-261127-folio-theme-token-check).

- Diagram block: `diagram: {svg, title, summary}` puts an Atlas interactive SVG (C4 view or flow) on the page as a
  figure with its caption. The SVG is sanitised (allowlisted elements and attributes, nothing that leaves the file,
  styles scoped per picture and following the theme), and the page carries one copy of Atlas's script, listed in the
  CSP by hash; any other script fails the build. Atlas's script and style are vendored
  (`scripts/atlas-vendor.sh`) (B-261205-folio-atlas-diagram-block).

- Chart block: `chart: {kind: bar | grouped-bar | line | scatter, …}` with inline rows or a CSV, YAML or JSON data
  file (and `type: time` on the x axis, series, an optional `y = x` line). folio draws the SVG at build time, the same
  bytes as the shared kit's fixtures, with the data table folded under it; with script the kit's `ui-chart` adds
  tooltips, keyboard, legend toggles and zoom (a chart with a reference line stays static). `network-ref` now allows
  the SVG namespace name inside a script. New interface keys `chart-data`, `chart-zoom-in`, `chart-zoom-out`,
  `chart-plot`; `chart.css` and `chart.js` are vendored at v0.68.0 (B-261205-folio-chart-blocks).

- Shared UI kit and version mark: every page now has the kit's Light / Dark / System theme choice (in place of the
  theme button) and an About panel with the folio version, kit tag, source commit and a copy of the diagnostics; the
  kit's `ui.css` and `ui.js` are vendored at v0.68.0 (`scripts/ui-vendor.sh`). The page carries a `folio.page/1` mark
  that `folio check` reads back, and `meta name="generator"`. New `folio build --reproducible` (also
  `SOURCE_DATE_EPOCH`) leaves the build time out: a plain `build` now records it, so use the flag for a page that must
  rebuild byte for byte. `script-src` lists a hash per inline script, without `'unsafe-inline'`. A change to the spec
  file alone now makes the committed page stale. New interface keys `theme-light`, `theme-dark`, `theme-system`,
  `about`, `close`, `copy-diagnostics`, `copy-failed`. Every page grew by about 15 KB
  (B-261205-folio-ui-parity-and-version-mark).

- Glossary block: `glossary: {from: glossary.yaml}` renders a vocabulary (A-Z strip, filterable list with a live count,
  `See also` links) in every language from one entry, and links the first use of each term per section (or an explicit
  `[[id]]` marker) to its entry, never inside headings, links, code or fragments. Schema 2 translates entries through
  units `glossary.<id>.term|def`. New rules `glossary-entry`, `glossary-unknown` and `glossary-unused` (an entry no text
  uses fails the check); new interface keys `see-also` and `glossary-az` (en, uk, ru); new
  `folio_render::render_report`; the JSON Schema has the new block. Every page grew by the glossary CSS (B-261127-folio-glossary-block).

- Code blocks: a fenced block is styled with the theme colours and gets a Copy button and a Wrap lines toggle (keyboard
  reachable; the block scrolls by keyboard). New interface keys `copy`, `copied`, `wrap` (en, uk, ru). The largest
  fixture page grew by 2366 bytes to 105497 (B-261205-folio-builtin-interactive-blocks, slice 4 of 6).

- Filter and sort: a line `{.filter}`, `{.sort}` or `{.filter .sort}` before a Markdown table or list, or
  `filter: true` on a `features` block, adds a filter box, facet chips for short repeating columns (status for feature
  cards) and sortable headers with `aria-sort`. Without script and in print the whole table or list shows. New
  interface keys `filter` and `sort` (en, uk, ru); the JSON Schema has the new `filter` key. The largest fixture page
  grew by 6847 bytes to 103131 (B-261205-folio-builtin-interactive-blocks, slice 3 of 6).

- Defaults: only `name`, `languages`, `title`, `sources` and `tabs` are required in `overview.yaml`. `theme` (a built-in
  neutral light and dark token set), `ui.footer`, `ui.command`, `ui.version`, `wordmark`, `tagline` and `schema` are
  optional. Missing and unknown keys are all reported in one run as `contract` findings. New `fixtures/minimal` to copy;
  no `schema_version` change (B-261127-folio-defaults-minimal).

- Example URLs: `folio check` no longer reports `network-ref` for an `http(s)://` address inside `<code>` (inline code
  or a fenced block); the same address in plain text still fails (B-261205-folio-builtin-interactive-blocks, slice 6).
  Narrow tables (slice 5) were already built: `data-label` on every body cell and the stacked layout at 640 px.

- Page search: `search: true` in `overview.yaml` adds a search box to the header (shown only when script runs). It
  finds text in every tab in the current language, lists up to 30 hits with tab and heading, and jumps to one (opens
  the tab and enclosing `<details>`, scrolls, outlines it). `/` focuses it; Up/Down choose, Enter jumps, Esc clears.
  New interface keys `search` and `search-none` (en, uk, ru); the JSON Schema has the new `search` key
  (B-261205-folio-builtin-interactive-blocks, slice 2 of 6).

- Deep links: a link or hash to any id inside a tab (`#some-id`) opens that tab, opens any enclosing `<details>`, and
  scrolls to the id, on load and on `hashchange`; the hash is no longer rewritten on load, so `#uk,dark,tab` survives a
  reload (B-261205-folio-builtin-interactive-blocks, slice 1 of 6).

- Packages renamed with the `evocaslab-` prefix: `evocaslab-folio` (the `folio` command, binary name unchanged),
  `evocaslab-folio-core`, `evocaslab-folio-render`, `evocaslab-folio-load`. Each `[lib] name` keeps the import
  name (`folio_core`, ...); `cargo -p` takes the new names. License holder spelled `EvoCASLab`.

- Ready to go public: licensed `MIT OR Apache-2.0` (was `UNLICENSED`; `LICENSE`, `LICENSE-MIT`, `LICENSE-APACHE`),
  `ARCHITECTURE.md`, `docs/user-stories.md`, a brand book (`brand/brand.yaml`, `docs/brand.md`), `dossier.yaml`, an
  agent skill (`skills/folio/SKILL.md`) and a README "Use with AI agents" section, a release workflow on `v*` tags,
  `just q-bulwark`, and CI actions pinned by commit SHA without persisted credentials.

- `folio agent-help` prints one plain-text page for AI agents (commands, flags, exit codes, JSON shapes). Every JSON
  object folio prints now carries `"schema_version": 1`: each `check --format json` line and each
  `i18n todo --json` entry (`i18n set --from` ignores it). Additive: existing keys are unchanged.

- `folio i18n update` follows whole sections: each section's units move to the section that now holds most of their
  English, so inserting or renumbering a `## N.` section leaves only the new section to translate (a heading whose
  number alone changed is renumbered in its translation). The Zorblat footer now names `OVERVIEW.md` and its units.

- Features block: `features: {from: docs/features.json}` inside a split renders one card per feature (name, status
  chip, summary) from the JSON of HQ's `docs-features list --json` (schema 1); a missing file or another schema fails
  the load. Schema 2 translates names and summaries through units `features.<id>.name|summary`. New interface keys
  `feature-built|partial|planned` in en, uk and ru. The Zorblat fixture shows three features.

- A Markdown block or section heading that falls back to English (a stale or missing unit) is marked on the page:
  `lang="en"`, a dashed rule and a "not translated yet" note in the page language (new interface key
  `untranslated` in en, uk and ru). Spec texts still fall back unmarked.

- Translation units (schema 2): a spec may write every text and its Markdown source in English only; the other
  languages come from `i18n/<lang>/*.yaml` units keyed by spec path or Markdown block and pinned to a hash of the
  English. New `folio i18n import|update|todo|set`, check codes `i18n-stale` (a warning for a `draft` language) and
  `i18n-orphan`; findings may be warnings (`"warning": true` in JSON), which do not fail the check. Languages gain
  `status: required|draft`. Schema 1 is still read. The Zorblat fixture is now schema 2 and builds the same page.

- Decisions and questions: new `decisions` and `questions` blocks (schema stays 1) render one card per item, with its
  `D-<n>` / `Q-<n>` id as the HTML id, status, date or issue, why, options considered, and links for `supersedes`,
  `evidence` and `blocks`; a `D-<n>` / `Q-<n>` in an item text links to its card. `folio check` gained
  `item-id-form`, `item-id-duplicate`, `item-ref-unresolved`, `question-answer` and `text-ref-unresolved` (also over
  the Markdown sources); the contract checks the date and every language. New interface keys (why, alternatives,
  supersedes, evidence, default, answer, blocks, `status-*`) in en, uk and ru. The composite fixture has both tabs.

- Removed the dead `td.when` CSS rule: the Python generator gave a "Takes effect" column cell the class `when` by
  matching hard-coded head words; folio never wrote that class. Emphasis in such a column now comes from the Markdown
  (`**2026-12-01**`), as the Zorblat fixture already does.

- Browser tests (slice 6): a CI job opens every fixture page in Chromium (Playwright) and checks reflow at 320 px per
  language, theme and tab, axe with zero violations, the tabs keyboard pattern, print shows every panel, and no console
  errors. Fixes from axe: the wordmark is now the page's `h1`, and the lead card heading is an `h3` (was `h4` under
  the panel's `h2`); the composite fixture's colour swatches got readable text.

- `folio check <dir> [--format json]` (slice 5): the spec contract plus the page rules (ids unique, in-page links
  resolve, no `http(s)://` outside a link href, size budget, the repo's `check.deny_patterns`, committed page
  current); exit 1 on any finding. JSON Lines output, one `{code, path, message}` per finding, for dossier. New
  optional `check: {deny_patterns, max_bytes}` key in `overview.yaml` (schema stays 1). Findings carry a code.

- Fragments (slice 4): an `include: {id, sections?}` block embeds a `<id>.fragment.html` natively (no iframe) after
  checking its `<id>.fragment.json` manifest (`folio_fragment: 1`): a source or font whose sha256 changed fails the
  build as a stale fragment, a `<script>` (or iframe, object, embed, base, meta, link, `on*` attribute) or an id
  without the `<id>-` prefix fails, links must resolve. A tab gets one table of contents over its includes; tokens
  CSS and each font file (by hash) are inlined once per page. New `fixtures/composite` covers it.

- Markdown and interface text (slice 3): table body cells carry their column head as `data-label`; the chrome's
  interface labels come from embedded `ui.{en,uk,ru}.yaml` maps (a test fails on a key missing in any of them), and
  `ui.skip`, `ui.tabs`, `ui.lang`, `ui.theme`, `ui.print` in `overview.yaml` became optional overrides; insta
  snapshot goldens of the fixture page's head and body.

- Schema 1 (slice 2): the model derives a JSON Schema (schemars 1.x); `folio schema` prints it, committed as
  `schema/overview.schema.json` with a staleness test. `schema: 1` is required, unknown keys fail the load with file
  and key, a text missing a brand language fails with its path and the language, tab findings carry the tab id.

- Walking skeleton (slice 1): the workspace (`folio-core`, `folio-render`, `folio-load`, `folio`), the CLI
  `folio build <dir> [--check]`, the Zorblat fixture with four tabs, the outline test against the Python
  generator's page, the determinism test, CI (fmt, clippy, docs, tests, cargo-deny, budgets). Spec "schema 0" is
  provisional.
