# Using folio: checks and translations

Install, first run and the commands are in the [README](../README.md); the keys and blocks of `overview.yaml` are
in [configuration.md](configuration.md).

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
| `theme-token` | every [theme variable](../README.md#theme-variables) has a value in the light and the dark scheme | the theme file |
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
