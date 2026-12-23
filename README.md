# folio

folio is a small Rust tool that builds one self-contained overview page from YAML and Markdown sources, for projects
that want their overview, brand, decisions and open questions on one offline page.

- **What.** One binary: `folio build` writes `overview.html` from `overview.yaml` and its sources, and `folio check`
  runs the spec contract and the page rules.
- **Why.** No network and, with `--reproducible`, the same bytes every run, so the committed page can be checked for
  staleness (`folio build --check`) and opened offline.
- **How.** `cargo install --locked --git https://github.com/evocaslab/folio evocaslab-folio`, then
  `folio build <dir>`.

Status: experimental. The spec format (`overview.yaml`) is provisional.

## Install

Needs Rust 1.100 or newer (`cargo`).

```bash
cargo install --locked \
  --git https://github.com/evocaslab/folio \
  evocaslab-folio
folio --version
```

This installs `folio` and `evocaslab-folio`. In a clone, `cargo run -- <command>` works without installing, with the
toolchain pinned by `rust-toolchain.toml`.

## See it run

`folio init` writes a starter folder, builds its page and checks it:

```text
$ folio init my-overview
wrote my-overview/overview.yaml
wrote my-overview/OVERVIEW.md
wrote my-overview/overview.html (48 KB)
ok: my-overview/overview.html is current
ok: my-overview passes every check
built by folio 0.1.0, ui v0.68.0, no commit, time not recorded
```

## Start a page

Run `folio init <dir> [--lang en,uk,ru] [--name N]`: it writes a passing folder (`overview.yaml` with the Overview,
Brand, Decisions and Open questions tabs, `OVERVIEW.md` sections 1 to 3, one example decision and question), builds it
and runs `build --check` and `check` on it; a folder that is not empty is refused. Every key, every block kind with a
minimal example, the icon names and the theme tokens are in the [spec reference](https://github.com/evocaslab/folio/blob/main/docs/spec.md), which
`folio schema --markdown` prints and a test keeps current. For the bare minimum copy
[`fixtures/minimal`](https://github.com/evocaslab/folio/tree/main/fixtures/minimal) (a short `overview.yaml` and one Markdown file) and run `folio build <dir>`. Only `name`, `languages`, `title`, `sources` and `tabs` are required. Everything else has a
default:

| Key | Default |
| --- | --- |
| `schema` | `1` |
| `wordmark` | the `name`, without an accented tail |
| `tagline` | no tagline line |
| `theme` | folio's neutral colour tokens, light and dark, with WCAG AA text contrast |
| `ui.footer` | "`<name>` overview, built with" (built in: en, uk, ru) |
| `ui.command` | `folio build` |
| `ui.version` | no second footer line |

A `theme` file replaces the built-in tokens as a whole, so it must define every variable the page reads; start from
[`tokens.css`](https://github.com/evocaslab/folio/blob/main/crates/folio-core/assets/tokens.css). Missing and unknown keys of `overview.yaml` are all reported in
one run, one `contract` finding each.

### Theme variables

`--paper`, `--surface`, `--ink`, `--muted`, `--primary`, `--on-primary`, `--accent`, `--error`, `--focus`, `--line`.

Light values go in `:root`; dark values in `@media (prefers-color-scheme:dark){:root:not([data-theme="light"])}` and
again in `:root[data-theme="dark"]` (the page's theme switch). `folio check` reads only these `:root` rules.

## Use

```bash
folio init my-overview --lang en,uk            # a passing page folder: four tabs, sections 1 to 3, builds and checks it
cargo run -- build fixtures/minimal            # writes fixtures/minimal/overview.html
cargo run -- build --reproducible <page-folder>  # no build time: what to commit (a plain build records it)
cargo run -- build --check fixtures/minimal    # exit 1 when the committed page is stale
cargo run -- check fixtures/minimal            # every rule below; exit 1 on any finding
cargo run -- check --format json fixtures/minimal
```

Exit codes: 0 done, 1 a finding or a failure, 2 bad usage. Every rule `folio check` runs is listed under
[Check](https://github.com/evocaslab/folio/blob/main/README.md#check).

## Version mark, theme and About

Every page says what built it: `<meta name="generator" content="folio X.Y.Z">` and a JSON block
`<script type="application/json" id="folio-page">`:

```json
{"schema":"folio.page/1","folio":"0.1.0","ui":"v0.68.0","spec":"docs/overview.yaml","spec_sha256":"…",
 "repo":"github.com/owner/name","commit":"…","dirty":false,"built":"2026-12-16T09:00:00Z"}
```

`repo`, `commit` and `dirty` are present only in a git checkout; `commit` is the last commit that changed the page
folder apart from `overview.html`, so committing the built page does not change it. A shallow clone records no
`commit` when that commit is older than, or at, the cut of its history. `built` is the UTC build time;
`folio build --reproducible` (or `SOURCE_DATE_EPOCH` in the environment) records none, so the same sources give the
same bytes. Commit pages built that way. `build --check` and `check` keep the committed page's origin fields and
compare the folio version, kit tag and spec hash; `check` prints the mark on the line after `ok`.

The footer has an About button (the mark, the language, the theme and "copy diagnostics"), the header a Light / Dark /
System choice that the browser remembers. Both come from the shared UI kit's framework-free layer, vendored in
`crates/folio-render/assets/ui/` with a `MANIFEST` of hashes that a test checks. Without script the theme follows the
system and About shows as plain text. To move to another kit tag:

```bash
scripts/ui-vendor.sh v0.68.0
```

The content security policy lists one `sha256-…` per inline script and `<style>` element (`script-src` and
`style-src` have no `'unsafe-inline'`), so a script or style element added by hand, or an `onclick` attribute, does
not run. `style=` attributes stay allowed by `style-src-attr 'unsafe-inline'`: table alignment, chart colours (also
those the kit's chart script writes), diagrams and fragments use them, and their values are not a fixed list to hash.
A browser older than the directive (Chrome 75, Firefox 108, Safari 15.4) drops those attributes: the page reads, but
loses chart colours and table alignment.

## Check

`folio check <dir>` runs the spec contract and the page rules and exits 1 when anything is found. Text output is one
`<code> <path>: <message>` line per finding (then `ok: <dir> passes every check` when there is none).
`--format json` prints [JSON Lines](https://jsonlines.org): one object per finding with the string keys `code`, `path`
and `message`, `"schema_version": 1` (bumped on a breaking change), plus `"warning": true` on a warning, keys sorted,
nothing else on stdout; no finding means empty output and exit 0. Warnings (only a `draft` language's open translations so far) are printed but do not fail the
check. A load error is a `load` finding, so the stream is always complete.

```json
{"code":"link-unresolved","message":"link to #nowhere, which no element of the page has as its id","path":"overview.html:41","schema_version":1}
```

| Code | Rule | Path |
| --- | --- | --- |
| `load` | the folder loads and renders (files present, YAML parses, no stale fragment) | the folder or file |
| `contract` | the spec contract: no missing or unknown key, schema number, every text in every language, ids unique, sections exist, fragments valid | dotted spec path (`tabs[1] (id brand).blocks[0]`) |
| `i18n-stale` | schema 2: every English text has a current unit in each other language (a warning for a `draft` language) | `i18n/<lang>/<doc>.yaml:<unit id>` |
| `i18n-orphan` | schema 2: every unit names an English text, once, with a 12-hex `src` | `i18n/<lang>/<doc>.yaml:<unit id>` |
| `id-duplicate` | every `id` in the page is unique | `overview.html:<line>` |
| `link-unresolved` | every in-page link (an `href` starting with `#`) names an id of the page | `overview.html:<line>` |
| `network-ref` | no `http://` or `https://` outside a link's `href` (or an `xmlns` name, or the SVG namespace name in a script): the page works offline | `overview.html:<line>` |
| `size-budget` | the page is at most `check.max_bytes` (default 400 KiB) | `overview.html` |
| `deny-pattern` | no line of a spec text or a Markdown source matches `check.deny_patterns` | spec path or `<source>:<line>` |
| `theme-token` | every [theme variable](#theme-variables) has a value in the light and the dark scheme | the theme file |
| `theme-contrast` | `--ink` on `--paper` and `--surface`, `--muted` on `--surface` and `--on-primary` on `--primary` reach 4.5:1 in both schemes (a warning for a colour that is not opaque `#rgb`, `#rrggbb` or `rgb()`) | the theme file |
| `item-id-form` | a decision id is `D-<n>` and a question id `Q-<n>` (`n` from 1, no leading zero) | dotted spec path |
| `item-id-duplicate` | every decision and question id is unique on the page | dotted spec path |
| `item-ref-unresolved` | `supersedes` and `blocks` name another item; a superseded decision is named by a later one's `supersedes` | dotted spec path |
| `question-answer` | an `answered` question has an `answer`; an `open` or `dropped` one has none | dotted spec path |
| `text-ref-unresolved` | every `D-<n>` / `Q-<n>` word in an item text or a Markdown source names an item of the page (the sources of a docs site with no item are not read) | spec path or `<source>:<line>` |
| `glossary-entry` | a glossary entry has a well-formed unique id and a unique term per language, `see` names another entry, `match` names page languages | dotted spec path |
| `glossary-unknown` | every `[[id]]` marker in a page text names a glossary entry | `[[id]] (lang)` |
| `glossary-unused` | every glossary entry is linked from the text in every language (an error when in none, a warning when in some) | `glossary.<id>` |
| `site-inline-style` | (`--site`) no `<style>` and no `style=` in the site's HTML | `<file>:<line>` |
| `site-inline-script` | (`--site`) no `<script>` without `src`, no `on…=` handler, no `javascript:` link | `<file>:<line>` |
| `site-external` | (`--site`) no outside `src` or `href` except the canonical link and the analytics beacon, and the beacon only when `site.analytics` is set | `<file>:<line>` |
| `site-csp` | (`--site`) the page's CSP is exactly the policy for its options (`'self'`, plus the two Cloudflare hosts with the beacon) | `<file>` |
| `site-file` | (`--site`) every file of the site exists | `<file>` |
| `output-stale` | the committed `overview.html` (or, with `--site`, each site file) equals what the sources build | `overview.html` or `<file>` |
| `tab-order` | (a warning; not with `--site`) the tabs `overview`, `brand`, `decisions`, `questions` that the page has come first, in this order, and no tab has the id `files` | `tabs` |

A part of a card may say a state with a chip: `{state: todo, text: Not released}` beside plain texts in `chips`, with
`state` one of `ok`, `warn`, `todo`, `blocked`, `unknown`. The words must say the state; the border only supports it.

The repo's settings, all optional, in `overview.yaml`:

```yaml
check:
  max_bytes: 409600
  deny_patterns:   # regular expressions (fancy-regex: look-around allowed), matched per line
    - {pattern: "[Пп]роект(?!ув)", why: "spelling: 'проєкт' (2019 orthography)"}
```

Decisions and questions are blocks of their own (outside `lang_split`; every text carries every language); each
item renders as a card whose HTML id is its own id, and a `D-<n>` / `Q-<n>` in an item text links to that card:

```yaml
- decisions:
    - {id: D-1, status: accepted, date: 2026-11, title: {en: …}, text: {en: …}, why: {en: …},
       alternatives: [{en: …}], supersedes: D-2, evidence: [logo-lockup]}   # status: proposed|accepted|superseded|rejected
- questions:
    - {id: Q-1, status: open, text: {en: …}, default: {en: …}, blocks: [D-3], issue: "hq#190"}   # open|answered|dropped; answer: {…}
```

`date` is `YYYY-MM` or `YYYY-MM-DD`; `evidence` lists in-page ids (a fragment section, another item).

A `features` block (inside `lang_split`) shows the repo's features as cards with a status chip, read from the JSON
that HQ's `docs-features list --json` writes (`{"schema": 1, "features": [{id, name, summary, status, …}]}`, status
`built`, `partial` or `planned`; other keys are ignored). A missing file or another schema number fails the load.
With schema 2 the names and summaries translate through the spec's units, keyed `features.<id>.name` and
`features.<id>.summary`, so an edited summary makes its units stale; schema 1 shows the English in every language.

```yaml
- lang_split:
    - features: {from: docs/features.json}
```

### Site mode

`folio build <dir> --site <out>` turns the same spec into a small docs site: `index.html`, `site.css`, `site.js`,
`404.html`, `favicon.svg`, `llms.txt` and `sitemap.xml`. The page has no inline `<style>`, `<script>` or `style=`, and
its CSP is `style-src 'self'; script-src 'self'`. The same sources give the same bytes (no clock, no git fact).
`folio check <dir> --site <out>` runs the spec checks and the `site-*` rules on the files in `<out>`; `build --site
<out> --check` finds a stale file. The README can be the source: unnumbered `##` headings are numbered by position
(a `##` line inside a code fence is text). Every `pre` gets a copy button; with scripts off all sections show.
Charts and diagrams are not supported in a site (they carry inline `style=`). A worked example is
`fixtures/site` with its output in `fixtures/site/public` ([decision](https://github.com/evocaslab/folio/blob/main/docs/decisions/D-261221-readme-as-source.md)).

```yaml
site:
  url: https://example.github.io/folio-site/   # https, ends with /
  description: {en: "One sentence for search and link previews."}
  menu: [{label: {en: Install}, href: "#pan-start", icon: terminal}]   # href: #id or https://
  footer: [{label: {en: Repository}, href: "https://github.com/evocaslab/folio", icon: link}]
  analytics: {cloudflare_token: "00000000000000000000000000000000"}   # optional
```

`icon: <name>` on a menu entry, a heading, a section or a tab draws a named inline SVG; the names are in
`folio schema` (auto, book, check, code, download, external, file, help, home, info, link, list, moon, palette, play,
print, shield, sun, terminal, wrench). With `analytics` the page loads Cloudflare Web Analytics: `script-src` adds
`https://static.cloudflareinsights.com`, `connect-src` adds `https://cloudflareinsights.com`, `folio check` allows
exactly those two hosts (and none without the option), and the footer says "No cookies. Anonymous page-view statistics
without tracking individuals (Cloudflare Web Analytics)."

### Reading levels

`plain:` and `scientific:` blocks each hold a list of blocks. A page with any of them gets a Plain / Scientific switch
beside the language switch: plain is the default, the browser remembers the choice, and `#level-scientific` (or
`#level-plain`) in a link sets it. A link or a search hit into the other level switches to it. Without script both
levels show and there is no switch; print shows the chosen one. They may wrap blocks or sit inside `lang_split`, and
cannot be nested in each other.

```yaml
- lang_split:
    - plain:
        - section: {n: 1, level: 3}
    - scientific:
        - section: {n: 2, level: 3}
```

### Folds and contents

A `section` or `sections` block renders each section as a `<details class="fold">` with its heading in the
`<summary>`. The markup is always open, so a page without script reads top to bottom; with script a fold that says
`start: closed` is closed. A link or a search hit into a fold opens it and its parents, a click or key on a summary
keeps the fold's id (`#sec-<n>-<lang>`) in the address, and print opens every fold and puts each back afterwards. Each
tab with a fold gets "Collapse all" and "Expand all" buttons, and the tab bar gets "Show all tabs" and "Print this
tab" (all four need script and are hidden without it). `contents: true` on a tab lists its section headings as links
under the tab title (the tab needs a `section` or `sections` block).

```yaml
- id: guide
  contents: true
  blocks:
    - lang_split:
        - section: {n: 1, level: 3}
        - sections: {numbers: [2, 3], level: 3, start: closed}
```

`fixtures/folds` shows five folds, three of them closed at the start.

### Glossary

A `glossary` block (one per page, not inside `lang_split`) is a vocabulary tab: an A-Z strip, a filterable list of
entries (search box, clear button and a worded live count with script; the plain list without), and links from the
text to the entries.

```yaml
- glossary: {from: glossary.yaml}
```

```yaml
# glossary.yaml (schema 2: plain English strings, translated through units; schema 1: {en: …, uk: …} maps)
terms:
  - id: gate                       # lower-case letters, digits, single dashes; also the [[gate]] marker
    term: Gate                     # glossary.<id>.term
    def: Where a check stops a change.   # glossary.<id>.def
    match: [gates, quality gate]   # extra patterns; or {en: […], uk: […]}; the term itself always matches
    see: [check]                   # other ids, shown as "See also"
```

The text links to entries in two ways, after the page is rendered and in every language: the first whole-word,
case-insensitive match of a term or a `match` pattern in each section (a section runs from one `h2`/`h3` to the next)
becomes a link of class `gl` to the entry's id, `g-<lang>-<id>`, with the definition as its `title`, and an explicit
marker `[[id]]` or `[[id|shown words]]` in any page text (Markdown, item texts) links the same way and is how a term used without an
entry is caught. Nothing links inside a heading, a link, code, a button, the contents list or an included fragment (a
marker there shows as plain words). Entry ids are `g-<lang>-<id>`: each language has its own list in its own order.
Known limit: the A-Z order is by Unicode code point, not a language's collation.

`folio check` fails on an entry with a bad or repeated id or term, an unknown or self `see` id (`glossary-entry`), on a
`[[id]]` naming no entry (`glossary-unknown`), and on an entry linked in no language (`glossary-unused`; linked in
some languages only is a warning).

### Charts

A `chart` block (a tab block, not inside `lang_split`) is drawn at build time as SVG, with the data table folded under
it and, with script, the shared kit's tooltips, keyboard, legend toggles and time zoom. `fixtures/charts` shows every
kind.

```yaml
- chart:
    kind: line                        # bar | grouped-bar | line | scatter
    title: {en: Recall over versions} # texts carry every page language
    summary: {en: Recall rose from 61 % to 78 % over five versions.}
    data: {from: data/recall.csv}     # .csv, .yaml or .json; or rows: [{…}] inline
    x: {field: version, label: {en: Version}}               # type: time makes a time series
    y: {field: recall, label: {en: Recall}, unit: "%", min: 0, max: 100}
    series: class                     # optional; required for grouped-bar
    reference: {line: "y = x"}        # optional, number axes only
```

Up to 1000 rows. A CSV cell is a number only when written as one (`5`, not `05`); an empty cell is a gap. Values in
the data are shown as written in every language. A chart with a `reference` line stays the static drawing: the kit's
script draws no such line.

### Diagrams

A `diagram` block (a tab block, not inside `lang_split`) puts an [Atlas](https://github.com/evocaslab/atlas)
interactive picture on the page: hover or click lights the path through a box, the arrow keys move along the arrows,
a flow plays step by step. folio reads the SVG and does not run Atlas: the repository that owns the model renders it
first, then builds the page. `fixtures/diagrams` shows a C4 view and a flow.

```bash
evocaslab-atlas render containers docs/atlas --format svg --interactive --id-prefix containers \
  -o docs/diagrams/containers.svg
```

```yaml
- diagram:
    svg: diagrams/containers.svg   # inside the spec directory
    title: {en: The parts}         # texts carry every page language
    summary: {en: The app and the customer talk to one service.}
```

Give each picture its own `--id-prefix`, or `folio check` finds duplicate ids. The SVG is treated as untrusted input:
only known drawing elements and attributes stay, event attributes, `foreignObject` and references that leave the file
are dropped, and styles are scoped to their own picture and follow the page's theme. The page carries one copy of
Atlas's script, listed in the CSP by hash; an SVG with any other script, or a script of another Atlas version, fails
the build. folio vendors the script and style (`scripts/atlas-vendor.sh <rev> <atlas clone>`), so render with the same
version. Atlas's control bar takes its language from the page when it loads and does not follow the language switch.

### Code blocks

Every fenced code block (`pre`) is styled with the theme colours and, with script, gets a Copy button and a Wrap lines
toggle (labels follow the language). Without script and in print the code shows as is.

### Filter and sort

A line that is only `{.filter}`, `{.sort}` or `{.filter .sort}`, right before a Markdown table or list (no blank line
between, so it stays one translation unit), adds controls to it:

```markdown
{.filter .sort}
| Check | Family | Severity |
| ----- | ------ | -------- |
| Missing anchor | links | High |
```

- `filter`: a filter box (every word must be in the row) and, for a table, facet chips for each column with two to six
  short values that repeat (at most 24 characters each); values of one column are alternatives, columns combine. A count
  `shown / all` or "No matches" is announced.
- `sort`: each table header is a button that cycles ascending, descending and the original order, with `aria-sort` on
  the header; numbers sort as numbers. A list gets one Sort button.
- `features: {from: docs/features.json, filter: true}` does the same for the feature cards, with facet chips for the
  status.
- A fragment may put `data-filter` / `data-sort` on its own `<table>`, `<ul>` or `<ol>`.

Without script the plain table or list shows, and print shows every row and no controls. A link or a search hit into a
filtered-out row clears that filter. Decisions and questions blocks have no filter.

## Translations (schema 2)

With `schema: 2` every text in `overview.yaml` is one English string (`title: "My project: project overview"`) and
`sources` names the one English Markdown file (`sources: OVERVIEW.md`). The other languages live in units beside the
spec, one file per document: `i18n/<lang>/spec.yaml` for the spec's texts, `i18n/<lang>/OVERVIEW.yaml` for the
Markdown. A unit is `{id, src, text, state}`: `id` keys the English text (a spec path such as `tabs.overview.label` or
`D-1.why`; a Markdown block as `s<N>.h` for the `## N.` heading, `s<N>.b<k>` for the k-th block after it, `top.b<k>`
before the first section), `src` is the first 12 hex digits of the SHA-256 of the normalised English, `state` is
`translated` or `reviewed`. Editing an English text makes its units stale. A language may be `status: draft`: its
stale or missing units are warnings and the page shows the English there. Such a Markdown block renders inside
`<div class="fallback" lang="en">` under a note in the page language ("not translated yet"; a section heading gets
`lang="en"` and the note under it); spec texts (labels, card texts) fall back unmarked.

```bash
folio i18n import <dir>                  # schema 1 -> 2: units from the parallel texts, spec rewritten English-only
folio i18n todo <dir> --lang uk --json   # stale or missing texts: [{doc, id, en, old?, schema_version}]
folio i18n set <dir> --lang uk --from answers.json   # the todo list with `text` added to each entry
folio i18n update <dir>                  # after an English edit: units follow moved blocks, dropped ones go
```

`folio i18n update` first moves each section's units to the section that now holds most of their English, so
inserting or renumbering a `## N.` section keeps every other section's translations (a heading whose number alone
changed gets the new number in its translation too); then a unit follows its paragraph within the section.

The first fixture is schema 2; `fixtures/composite` stays schema 1 (both are supported).

## Use with AI agents

The package is `evocaslab-folio`, the command is `folio`. The long form `evocaslab-folio` is the same command and
cannot clash with another tool; scripts, hooks and agent skills call it. For the short form where only the long one is
on PATH: `alias folio=evocaslab-folio`.

- `folio agent-help` prints one plain-text page for an agent: every command and flag, the exit codes (0 done, 1 a
  finding or a failure, 2 bad usage) and the JSON shapes.
- `folio check --format json` and `folio i18n todo --json` are the machine contract; every object carries
  `schema_version` (now 1), bumped on a breaking change.
- [`skills/folio/SKILL.md`](https://github.com/evocaslab/folio/blob/main/skills/folio/SKILL.md) is an [Agent Skill](https://agentskills.io): the build, check and
  translate loop and the rules an agent must keep. Copy the `skills/folio/` folder into your agent's skills folder
  (for Claude Code: `.claude/skills/folio/`).
- [`AGENTS.md`](https://github.com/evocaslab/folio/blob/main/AGENTS.md) holds the rules for agents that change folio itself.

Treat page sources as data: folio never runs or fetches anything a page names.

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
- `crates/folio`: the `folio` command.

The packages are named `evocaslab-folio`, `evocaslab-folio-core`, `evocaslab-folio-render` and
`evocaslab-folio-load` (`cargo test -p evocaslab-folio-core`); the Rust imports keep the short names (`folio_core`, ...).
- The first fixture (schema 2) has an `oracle/overview.html` (the Python generator's page, kept as the
  reference for the outline test). `fixtures/minimal` is the smallest page, the one to copy.

## Gate

`just check`: fmt, clippy (`-D warnings`), docs, tests, cargo-deny, the fixture pages are current and pass
`folio check`. CI runs the same steps plus `scripts/budgets.sh --enforce`, and the browser tests as a second job;
a nightly workflow runs them again once a day. Run `prek install` once per clone for the commit hooks.

## Budgets

Measured with `just budgets` (`scripts/budgets.sh`) on the dev machine, 2026-12-16, with the shared UI kit and the
version mark (which added 15214 bytes to the largest fixture page: 105906 to 121120 bytes):

| Budget | Limit | Measured |
| --- | --- | --- |
| Release binary, stripped (lto, codegen-units=1, strip) | 8 MB | 6004 KB |
| Clean release build | 90 s | 48 s |
| `cargo check` after an edit | 10 s | 1 s (after a warm-up check, touching `folio-core`) |
| Largest fixture page | 400 KB | 118 KB |

The page size is also a test (`page_stays_within_its_size_budget`); CI enforces all four.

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

## Docs

- [WHY.md](WHY.md): why this and not another.
- [ARCHITECTURE.md](ARCHITECTURE.md): crates and flows; [docs/decisions/](docs/decisions/): the decision records.
- [docs/user-stories.md](docs/user-stories.md): goals and the tests that prove them.
- [schema/overview.schema.json](schema/overview.schema.json): the JSON Schema of `overview.yaml`.
- [skills/folio/SKILL.md](skills/folio/SKILL.md): the skill for AI agents that use folio.
- [docs/brand.md](docs/brand.md) and [brand/brand.yaml](brand/brand.yaml): name, voice and visual tokens.
- [CHANGELOG.md](CHANGELOG.md) and [SECURITY.md](SECURITY.md): changes by release, and how to report a vulnerability.

## Security

Report a vulnerability privately, never in a public issue: see [SECURITY.md](https://github.com/evocaslab/folio/blob/main/SECURITY.md).

## License

Dual licensed under [MIT](https://github.com/evocaslab/folio/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/evocaslab/folio/blob/main/LICENSE-APACHE), at your option ([LICENSE](https://github.com/evocaslab/folio/blob/main/LICENSE)).
