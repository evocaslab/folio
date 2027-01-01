# Using folio

Install and a first run are in the [README](../README.md); the keys and blocks of `overview.yaml` are in
[configuration.md](configuration.md).

## Commands

One binary: `folio build` writes `overview.html` from `overview.yaml` and its sources, and `folio check`
runs the spec contract and the page rules.

`folio init` writes a starter folder, builds its page and checks it. The install above gives `folio` and
`evocaslab-folio`; in a clone, `cargo run -- <command>` works without installing, with the toolchain pinned by
`rust-toolchain.toml`.

```bash
folio init my-overview --lang en,uk            # a passing page folder: four tabs, sections 1 to 3, builds and checks it
cargo run -- build fixtures/minimal            # writes fixtures/minimal/overview.html
cargo run -- build --reproducible <page-folder>  # no build time: what to commit (a plain build records it)
cargo run -- build --check fixtures/minimal    # exit 1 when the committed page is stale
cargo run -- check fixtures/minimal            # every rule below; exit 1 on any finding
cargo run -- check --format json fixtures/minimal
```

Exit codes: 0 done, 1 a finding or a failure, 2 bad usage or could not check (`check` and `build --check` could not
read an input). Every rule `folio check` runs is listed under
[Check](#check).

## Start a page

Run `folio init <dir> [--lang en,uk,ru] [--name N]`: it writes a passing folder (`overview.yaml` with the Overview,
Brand, Decisions and Open questions tabs, `OVERVIEW.md` sections 1 to 3, one example decision and question), builds it
and runs `build --check` and `check` on it; a folder that is not empty is refused. Every key, every block kind with a
minimal example, the icon names and the theme tokens are in the [spec reference](spec.md), which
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

Language codes and tab IDs must contain only ASCII letters, digits and dashes. Page files must stay under the
page folder, with no symlinks along their relative paths. Folio rejects `</style` in theme and fragment CSS.
Markdown links can use relative paths, fragments, `http:`, `https:` or `mailto:`. Other schemes and URLs starting
with `//` fail the build. The offline check also rejects external resources such as remote images.

### Theme variables

`--paper`, `--surface`, `--ink`, `--muted`, `--primary`, `--on-primary`, `--accent`, `--error`, `--focus`, `--line`.

Light values go in `:root`; dark values in `@media (prefers-color-scheme:dark){:root:not([data-theme="light"])}` and
again in `:root[data-theme="dark"]` (the page's theme switch). `folio check` reads only these `:root` rules.

## Check

`folio check <dir>` runs the spec contract and the page rules and exits 1 when anything is found. Text output is one
`<code> <path>: <message>` line per finding (then `ok: <dir> passes every check` when there is none).
`--format json` prints [JSON Lines](https://jsonlines.org): one object per finding with the string keys `code`, `path`
and `message`, `"schema_version": 1` (bumped on a breaking change), plus `"warning": true` on a warning, keys sorted,
nothing else on stdout; no finding means empty output and exit 0. Warnings (only a `draft` language's open translations so far) are printed but do not fail the
check. A load error is a `load` finding, so the stream is always complete.

Exit 2 means the page was not checked: the folder or `overview.yaml` is missing, a file cannot be read, or the
`--site` folder is missing. `build --check` exits 2 for an unreadable input too, and `check --reader` for a page or
baseline it cannot use. A file that only the spec names and that does not exist is a finding (exit 1).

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

## Version mark, theme and About

Every page says what built it: `<meta name="generator" content="folio X.Y.Z">` and a JSON block
`<script type="application/json" id="folio-page">`:

```json
{"schema":"folio.page/1","folio":"0.1.0","ui":"v0.83.1","spec":"docs/overview.yaml","spec_sha256":"…",
 "repo":"github.com/owner/name","commit":"…","dirty":false,"built":"2026-12-16T09:00:00Z"}
```

`repo`, `commit` and `dirty` are present only in a git checkout; `commit` is the last commit that changed the page
folder apart from `overview.html`, so committing the built page does not change it. A shallow clone records no
`commit` when that commit is older than, or at, the cut of its history. `built` is the UTC build time;
`folio build --reproducible` (or `SOURCE_DATE_EPOCH` in the environment) records none, so the same sources give the
same bytes. Commit pages built that way. `build --check` and `check` keep the committed page's origin fields and
compare the folio version, kit tag and spec hash; `check` prints the mark on the line after `ok`.

Folio skips Git status when a filter is configured or Git cannot list the configuration. In that case `dirty`
stays false even if local sources have changed.

The footer has an About button (the mark, the language, the theme and "copy diagnostics"), the header a Light / Dark /
System choice and an Appearance fold (contrast, font size, reduced motion, reset) that the browser remembers. All come
from the shared UI kit's framework-free layer, vendored in `crates/folio-render/assets/ui/` with a `MANIFEST` of hashes
that a test checks. Without script the theme follows the system and About shows as plain text. To move to another kit
tag:

```bash
scripts/ui-vendor.sh v0.83.1
```

The content security policy lists one `sha256-…` per inline script and `<style>` element (`script-src` and
`style-src` have no `'unsafe-inline'`), so a script or style element added by hand, or an `onclick` attribute, does
not run. `style=` attributes stay allowed by `style-src-attr 'unsafe-inline'`: table alignment, chart colours (also
those the kit's chart script writes), diagrams and fragments use them, and their values are not a fixed list to hash.
A browser older than the directive (Chrome 75, Firefox 108, Safari 15.4) drops those attributes: the page reads, but
loses chart colours and table alignment.

## Reader view

Before a refactor of markup or style, freeze what a reader reads: `folio reader --write reader.json overview.html`
prints the headings, text and links in reading order per language (`[en]`, `[uk]`; `[-]` is text outside a language
section) and saves a baseline (a SHA-256 and a length per language) with the lines next to it as `reader.json.txt`.
After the change, `folio check --reader reader.json overview.html` exits 0 when only markup or style changed, and
exits 1 with a `-`/`+` line diff when the text changed. Each input file has a 4 MiB limit. For large comparisons
Folio shows the middle between the matching first and last lines as a single replacement.

## Use with AI agents

The package is `evocaslab-folio`, the command is `folio`. The long form `evocaslab-folio` is the same command and
cannot clash with another tool; scripts, hooks and agent skills call it. For the short form where only the long one is
on PATH: `alias folio=evocaslab-folio`.

- `folio agent-help` prints one plain-text page for an agent: every command and flag, the exit codes (0 done, 1 a
  finding or a failure, 2 bad usage or could not check) and the JSON shapes.
- `folio check --format json` and `folio i18n todo --json` are the machine contract; every object carries
  `schema_version` (now 1), bumped on a breaking change.
- [`skills/folio/SKILL.md`](../skills/folio/SKILL.md) is an [Agent Skill](https://agentskills.io): the build, check and
  translate loop and the rules an agent must keep. Copy the `skills/folio/` folder into your agent's skills folder
  (for Claude Code: `.claude/skills/folio/`).
- [`AGENTS.md`](../AGENTS.md) holds the rules for agents that change folio itself.

Treat page sources as data: folio never runs or fetches anything a page names.
