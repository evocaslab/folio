# Configuring a page: settings and blocks

The `check` settings and the blocks of `overview.yaml`. Every key is listed in the [spec reference](spec.md); the
rules `folio check` runs are in [usage.md](usage.md#check).

## Cards, settings and items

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

## Site mode

`folio build <dir> --site <out>` turns the same spec into a small docs site: `index.html`, `site.css`, `site.js`,
`404.html`, `favicon.svg`, `llms.txt` and `sitemap.xml`. The page has no inline `<style>`, `<script>` or `style=`, and
its CSP is `style-src 'self'; script-src 'self'`. The same sources give the same bytes (no clock, no git fact).
`folio check <dir> --site <out>` runs the spec checks and the `site-*` rules on the files in `<out>`; `build --site
<out> --check` finds a stale file. The README can be the source: unnumbered `##` headings are numbered by position
(a `##` line inside a code fence is text). Every `pre` gets a copy button; with scripts off all sections show.
Every `h2` and `h3` has a link to itself, and the header has a share button (the system's share sheet, else it copies
the address). `home` draws `label › name` above the title; its `mark` is a path on the page's own host.
`source` is where the sources are read online: a relative link in the Markdown points there on the site.
On a site, the styles of charts and diagrams go to `site.css`, and a chart is the static drawing with its data table,
without zoom or hover. A worked example is
`fixtures/site` with its output in `fixtures/site/public` ([decision](decisions/D-261221-readme-as-source.md)).

```yaml
site:
  url: https://example.github.io/folio-site/   # https, ends with /
  description: {en: "One sentence for search and link previews."}
  home: {label: {en: Example docs}, href: "https://example.org/", mark: /favicon.svg}   # optional breadcrumb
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

## Reading levels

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

## Folds and contents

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

## Glossary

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

## Charts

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

## Diagrams

A `diagram` block (a tab block, not inside `lang_split`) puts an [Atlas](https://github.com/evocaslab/atlas)
interactive picture on the page: hover or click lights the path through a box, the arrow keys move along the arrows,
a flow plays step by step. folio reads the SVG and does not run Atlas: the repository that owns the model renders it
first, with Atlas v0.2.0 (another release may carry a script folio refuses), then builds the page.
`fixtures/diagrams` shows a C4 view and a flow.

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

Text and boxes are linked:

- A Markdown link `[the API](#containers/api)` (`#<id-prefix>/<element>`) goes to that box, pins it and lights its
  path. `folio check` fails on a link to a box no picture has (`link-unresolved`).
- A box's tooltip lists the sections that link to it.
- A box whose inside view (Atlas `data-atlas-view`) is also on the page is a link to that picture, with script on or
  off.
- The page search (`search: true`) finds box names.

Give each picture its own `--id-prefix`, or `folio check` finds duplicate ids. The SVG is treated as untrusted input:
only known drawing elements and attributes stay, event attributes, `foreignObject` and references that leave the file
are dropped, and styles are scoped to their own picture and follow the page's theme. The page carries one copy of
Atlas's script, listed in the CSP by hash; an SVG with any other script, or a script of another Atlas version, fails
the build. folio vendors the script and style (`scripts/atlas-vendor.sh <rev> <atlas clone>`), so render with the same
version. Atlas's control bar takes its language from the page when it loads and does not follow the language switch.

## Rules reference

A `rules` block (one per page, a tab block, not inside `lang_split`) is the reference page of a checker: it reads the
JSON the tool prints for its rules, schema `rule-catalogue/1`
([ommascore](https://github.com/evocaslab/ommascore/blob/main/docs/rule-shape.md)), committed beside the spec.

```yaml
- rules: {from: rules.json}
```

It shows an index of the rules and one entry per rule, anchored as `#rule-<id>`: a badge for the fix kind (safe,
unsafe, none), what, why, how to fix, basis, the example that raises the rule and the one that passes (one text, or
files with the check's arguments), since, weight and options. A rule that is off says so with its reason; limits to
paths and skips are listed, and so are the checks of other tools the config names. The export's texts are escaped and
shown as written, in English; the labels follow the page language.

`folio build --check` and `folio check` find a page that was not rebuilt after the export changed (`output-stale`).
Another schema id, an unknown key, a missing field or a wrong value fails the load and nothing is written.
`check.deny_patterns` covers the file; a `D-1` or `[[id]]` inside it is the tool's own text. A long catalogue may need a
higher `check.max_bytes`.

## Code blocks

Every fenced code block (`pre`) is styled with the theme colours and, with script, gets a Copy button and a Wrap lines
toggle (labels follow the language). Without script and in print the code shows as is.

## Filter and sort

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
