# Overview gaps: what the source generator did that folio does not, and how to make a new page cheap

Date: 2026-11-27. Request: R-2611271601-811e ("get experience from the source project, improve folio, analyse the
overview so that we can create something like that; improve the ability to create overviews").

folio was extracted from the overview generator of a private proof of concept (a set of stdlib Python scripts that
rewrote one hand-kept HTML file between marker comments, fed by about fifteen YAML data files and Markdown). That
project's content stays private: this note names engineering mechanisms only. Source facts were read from the local
clone's tool docstrings and design notes; folio facts from this repo at `origin/main` (a09f137), with `file:line`.

## 1. Feature table

Effort: s under a day, m one to three days, l more. Value: how many pages gain and how much.

| Mechanism | Source generator (how) | folio today | Gap | Effort | Value |
| --- | --- | --- | --- | --- | --- |
| Outline from data | one outline file: number, icon, parent, audience, title and short contents title per section; headings and the contents list are rendered from it | partial: tabs (`crates/folio-core/src/model.rs:442`), `## N.` sections picked by number (`model.rs:245-258`, `source.rs`); no contents list, no section icon | a contents list per tab, built from the section headings | s | medium |
| Audience views | the page is one file shown as views (tabs per audience); one view shown, kept in the hash, a select under 600 px, "show the whole document" and "print this view"; without script every view shows | partial: fixed tabs, hash state (`crates/folio-render/assets/page.js:13-14`), the tabs pattern (`page.js:49`), print shows every panel; no "show all", no "print this tab" | "show all" and "print this tab" buttons; an optional `audience` per tab | s | medium |
| Folding | every section is a native `<details>`, open in the markup (no script and print show all); the script closes the ones marked closed; a link or hash into a fold opens it and its parents; toggling keeps the id in the hash; collapse all / expand all; print opens every fold and restores | no | folds per section with a start state, hash opening, collapse and expand all | m | high on long pages |
| Glossary | a term list (id, term, match patterns, definition, see-also, per language); the first use of a term per section and language becomes a link with the definition as a tooltip; an appendix with an A-Z strip, search, clear button and a worded live count; idempotent rebuild | no | a `glossary` block and a first-use linker over the rendered text | m | high |
| Field help | a legend file: each field label of a card or table with a one-line meaning, shown as a "?" fold next to the label | no: a card has heading, text, chips (`model.rs:212-223`) | an optional `help` text on a card part or table head, rendered as a fold | s | medium |
| Use-case catalogue | Markdown entries with a structured comment header (id, group, status, actor, goal, benefit, roles allowed, undecided roles, activity, phase, open question); a story map by activity, status by group, a role matrix whose undecided cells link to the question; a filter bar (role, group, state, text, "only open decisions") filtering list and matrix together, a live count, hidden without script, undone in print | partial: a `features` block reads a generated JSON with a status chip per feature (`crates/folio-render/src/parts.rs:72-95`, `model.rs:269-311`) | a catalogue block with grouping, a role matrix and a filter bar | l | high, but only for pages with many use cases |
| Requirements with evidence | functional and non-functional requirements with priority, status and evidence (tests, checks, links, backlog items); "built" must name a test; to feed folio, the project wrote a pre-processor that generates `overview.yaml` and the Markdown, because folio has no such block and escapes raw HTML | no | covered by HQ `B-261125-quality-req-i18n-yaml-folio`; not filed again here | m | high (a real consumer already worked around it) |
| Roadmap by phase | use cases grouped by delivery phase with their state, the question each waits on and the open backlog items that name it; the check fails when a planned entry has no item | no | belongs with the catalogue block; the backlog link is HQ data, not folio's | m | medium |
| Decisions and questions | ids, status, date, why, alternatives, evidence, `supersedes`; questions with default, what they block, answer | yes: `crates/folio-core/src/items.rs:13-21`, `model.rs:329-425`, id and reference rules | none | - | - |
| Risk register | ranked risks (likelihood x impact) feeding a heat map, cards and a top-3 list; every count on the page comes from one function | no | a `risks` block (ranked cards plus a small matrix) | m | medium on owner-facing pages |
| Summary tiles and charts | tiles and small charts from data arrays (phases, sizes, cost) | no: Markdown tables only (`crates/folio-render/src/markdown.rs:27`) | a `tiles` block; charts later | m | low to medium |
| Diagrams | generated SVG per language inlined, ids prefixed, fixed sizes dropped, colour scheme bound to the page theme, one shared hover and step-through script; a headless test that the controls work | partial: a fragment can carry HTML sections (`crates/folio-core/src/fragment.rs:1-6`), but fragments may not hold a script and Markdown raw HTML is escaped (`markdown.rs:1`) | a `diagram` block that inlines an SVG file with id prefix and theme binding (no script first) | m | high (architecture pages) |
| Narrative callouts | plain text with callout boxes (verdict, note) and an in-page link syntax | partial: CommonMark plus tables; a fallback note exists (`parts.rs:120`) | callout syntax in Markdown (a blockquote marker) | s | medium |
| Interface text out of code | a text table per language for every label the generators add | yes: `crates/folio-render/assets/ui.<lang>.yaml`, `ui:` overrides (README "Layout") | none | - | - |
| Languages | parallel spans per element in two languages | ahead: English source plus hashed units, stale and orphan rules, draft languages (`crates/folio-core/src/i18n.rs`) | none | - | - |
| Brand fragment | inlined between markers, patched afterwards | yes: `include` block with manifest, hash and prefix checks (`fragment.rs`) | none | - | - |
| Theme, language, print | yes | yes (`page.js:2-47`, `page.css:113`) | none | - | - |
| Contrast check | WCAG AA for the text and background pairs of the colour variables, light and dark | no: an empty `:root{}` theme passes `folio check` (tried, section 2) | a theme-token rule: every variable the page reads is defined in both schemes, text pairs meet AA | s | high |
| Static page checks | no network, anchors resolve, forbidden words, every image named, no script or style inlined twice, data schema | mostly yes: `network-ref`, `link-unresolved`, `id-duplicate`, `deny-pattern`, `size-budget`, contract (`crates/folio-core/src/rules.rs:19-29`); no image-name rule | an `img-name` rule (`<img>` alt, `svg[role=img]` label) | s | medium |
| Browser checks | axe in both languages and themes, chips at 320 px, diagram controls | partial: the browser tests run on folio's own fixtures only (`tests/browser/overview.spec.ts:89-150`); a consumer page gets no axe or reflow run | a documented way to run them on any page (`folio`-independent script or a pnpm package) | m | medium |
| Reader-view baseline | the page reduced to per-language lines with a hash, compared before and after a refactor | no | filed already: HQ `B-261127-folio-reader-view-baseline` | m | medium |
| PDF | a contents page with page numbers, bookmarks, a footer stamp, folds open, checked after printing | print CSS only | later; low until a page is sent as a file | m | low |

Top five by value per effort: the contrast and theme-token check (s), folds with a contents list (m), the glossary
(m), the diagram block (m) and field help (s). The requirements block is the most proven need but has its own item.

## 2. Ease of creating an overview

**Tried on 2026-11-27** in a scratch folder with the current binary: the smallest page that passes `folio check` is
three files, about 30 lines in all: `overview.yaml` (22 lines), `OVERVIEW.md` (one `## 1.` section) and a theme CSS
file. It took four `check` runs, because the YAML loader stops at the first missing field: `theme` first, then `ui`
(`footer`, `command`, `version` are required, `model.rs:185-206`), then the missing page.

Friction found:

1. **No scaffold.** There is no `init`; a new repo copies a fixture (`fixtures/mentalang/overview.yaml`, 106 lines)
   and deletes what it does not need.
2. **Required plumbing.** `theme` and `ui` are required although a neutral theme and the footer text could default.
3. **Undocumented theme contract.** The page CSS reads ten variables (`--paper`, `--surface`, `--ink`, `--muted`,
   `--primary`, `--on-primary`, `--accent`, `--error`, `--focus`, `--line`); nothing lists them, and a theme that
   defines none still passes the check and renders without colours.
4. **Undocumented vocabulary.** Tab icons are a closed set of four names (`crates/folio-render/src/icons.rs:6-17`);
   block kinds and their keys are only in `folio schema` and a few README samples.
5. **Wiring is left to the repo.** The skill tells an agent to run `build --check` in CI, but gives no hook or recipe
   to paste.

Time (estimate, not measured): about 15 minutes for someone who knows folio to get a passing one-tab page; one to
three hours for a first-time agent to reach the standard four tabs with decisions, questions and a second language.

Changes that would cut it most, smallest first:

1. **Defaults and one minimal example**: `theme` and `ui` optional (a built-in neutral light and dark token set, a
   footer built from `name`); all missing fields reported in one run; `fixtures/minimal` as the copy source. s.
2. **A theme-token check**: every variable the page reads is defined for light and dark, and the text pairs meet
   WCAG AA; an empty theme fails with the list of missing names. s.
3. **`folio init <dir> [--lang ...]`**: writes a passing folder with the four standard tabs, sections 1 to 3, one
   example decision and question, the default tokens, and prints the hook and recipe lines to paste; a test builds
   and checks what it writes. s to m.
4. **A spec reference**: one page (generated from the schema, checked by a test) with every block kind, a minimal
   example per kind, the icon names and the token names; linked from the skill and `agent-help`. m.

Then the content mechanisms (folds and contents, glossary, diagrams, field help) make the page worth writing.

## Items

Filed in HQ (folio's backlog lives there, AGENTS.md), each with `request: R-2611271601-811e`:
`B-261127-folio-defaults-minimal` (s), `B-261127-folio-theme-token-check` (s), `B-261127-folio-init-and-reference` (m),
`B-261127-folio-folds-and-contents` (m), `B-261127-folio-glossary-block` (m). Next candidates, not filed: the diagram
block, field help, the image-name rule, a risk block, browser checks for consumer pages.

## Sources

Local files only, read 2026-11-27: the source project's generator docstrings and its two overview design notes (local
clone, not quoted); folio at a09f137 (paths above); a scratch run of `folio check` and `folio build`; HQ's harvest note on the
source project and `docs/design/project-overview-standard.md` (private HQ repo).
