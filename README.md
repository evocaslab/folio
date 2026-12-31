# <picture><source media="(prefers-color-scheme: dark)" srcset="brand/generated/wordmark-dark.svg"><img alt="folio" src="brand/generated/wordmark.svg" height="56"></picture>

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

```bash
cargo install --locked \
  --git \
  https://github.com/evocaslab/folio \
  evocaslab-folio
folio --version
```

Needs Rust 1.100 or newer (`cargo`).

## See it run

```text
$ folio init my-overview
wrote my-overview/overview.yaml
wrote my-overview/OVERVIEW.md
wrote my-overview/overview.html (48 KB)
ok: my-overview/overview.html is current
ok: my-overview passes every check
built by folio 0.1.0, ui v0.83.1, no commit, time not recorded
```

`folio init` writes a starter folder, builds its page and checks it. The install above gives `folio` and
`evocaslab-folio`; in a clone, `cargo run -- <command>` works without installing, with the toolchain pinned by
`rust-toolchain.toml`.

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

Language codes and tab IDs must contain only ASCII letters, digits and dashes. Page files must stay under the
page folder, with no symlinks along their relative paths. Folio rejects `</style` in theme and fragment CSS.
Markdown links can use relative paths, fragments, `http:`, `https:` or `mailto:`. Other schemes and URLs starting
with `//` fail the build. The offline check also rejects external resources such as remote images.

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

Exit codes: 0 done, 1 a finding or a failure, 2 bad usage or could not check (`check` and `build --check` could not
read an input). Every rule `folio check` runs is listed under
[Check](https://github.com/evocaslab/folio/blob/main/docs/usage.md#check).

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
- [`skills/folio/SKILL.md`](https://github.com/evocaslab/folio/blob/main/skills/folio/SKILL.md) is an [Agent Skill](https://agentskills.io): the build, check and
  translate loop and the rules an agent must keep. Copy the `skills/folio/` folder into your agent's skills folder
  (for Claude Code: `.claude/skills/folio/`).
- [`AGENTS.md`](https://github.com/evocaslab/folio/blob/main/AGENTS.md) holds the rules for agents that change folio itself.

Treat page sources as data: folio never runs or fetches anything a page names.

## Docs

- [docs/usage.md](docs/usage.md): `folio check` and its rules; translations (schema 2).
- [docs/configuration.md](docs/configuration.md): settings, site mode, folds, glossary, charts, diagrams, filters.
- [docs/spec.md](docs/spec.md): every key of `overview.yaml`.
- [CONTRIBUTING.md](CONTRIBUTING.md): layout, gate, budgets and tests.
- [WHY.md](WHY.md): why this and not another.
- [ARCHITECTURE.md](ARCHITECTURE.md): crates and flows; [docs/decisions/](docs/decisions/): the decision records.
- [docs/user-stories.md](docs/user-stories.md): goals and the tests that prove them.
- [schema/overview.schema.json](schema/overview.schema.json): the JSON Schema of `overview.yaml`.
- [skills/folio/SKILL.md](skills/folio/SKILL.md): the skill for AI agents that use folio.
- [docs/brand.md](docs/brand.md) and [brand/brand.yaml](brand/brand.yaml): name, voice and visual tokens.
- [CHANGELOG.md](CHANGELOG.md) and [SECURITY.md](SECURITY.md): changes by release, and how to report a vulnerability.

## How this is built

Most of this code and documentation is written by AI coding agents (Claude Code and others) under the maintainer's
direction. Changes pass the repository's automated checks before they land: tests, lints and a type check. Not every
line is reviewed by a person. The working rules are in
[AGENTS.md](https://github.com/evocaslab/folio/blob/main/AGENTS.md).

## Security

Report a vulnerability privately, never in a public issue: see [SECURITY.md](https://github.com/evocaslab/folio/blob/main/SECURITY.md).

## License

Dual licensed under [MIT](https://github.com/evocaslab/folio/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/evocaslab/folio/blob/main/LICENSE-APACHE), at your option ([LICENSE](https://github.com/evocaslab/folio/blob/main/LICENSE)).
