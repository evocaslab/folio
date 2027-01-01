# <picture><source media="(prefers-color-scheme: dark)" srcset="brand/generated/wordmark-dark.svg"><img alt="folio" src="brand/generated/wordmark.svg" height="56"></picture>

folio is a small Rust tool that builds one self-contained overview page from YAML and Markdown sources, for projects
that want their overview, brand, decisions and open questions on one offline page.

Status: experimental. The spec format (`overview.yaml`) is provisional.

## Install 📦

```bash
cargo install --locked \
  --git \
  https://github.com/evocaslab/folio \
  evocaslab-folio
folio --version
```

Needs Rust 1.100 or newer (`cargo`).

## Use 🚀

```text
$ folio init my-overview
wrote my-overview/overview.yaml
wrote my-overview/OVERVIEW.md
wrote my-overview/overview.html (48 KB)
ok: my-overview/overview.html is current
ok: my-overview passes every check
built by folio 0.1.0, ui v0.83.1, no commit, time not recorded
```

## Docs 📚

- [docs/usage.md](docs/usage.md): commands, starting a page, `folio check` and its rules, translations, the reader view.
- [docs/configuration.md](docs/configuration.md): settings, site mode, folds, glossary, charts, diagrams, filters.
- [docs/spec.md](docs/spec.md): every key of `overview.yaml`.
- [docs/user-stories.md](docs/user-stories.md): goals and the tests that prove them.
- [docs/brand.md](docs/brand.md) and [brand/brand.yaml](brand/brand.yaml): name, voice and visual tokens.
- [docs/decisions/](docs/decisions/): the decision records; [ARCHITECTURE.md](ARCHITECTURE.md): crates and flows.
- [docs/architecture/](docs/architecture/): the dev-flow model; [docs/research/](docs/research/): research notes.
- [docs/site/](docs/site/): the generated docs site; [docs/site-theme.css](docs/site-theme.css): its colours.
- [CONTRIBUTING.md](CONTRIBUTING.md): layout, gate, budgets and tests; [WHY.md](WHY.md): why this and not another.
- [schema/overview.schema.json](schema/overview.schema.json): the JSON Schema of `overview.yaml`.
- [CHANGELOG.md](CHANGELOG.md) and [SECURITY.md](SECURITY.md): changes by release, and how to report a vulnerability.

## Use with AI agents 🤖

`folio agent-help` prints every command for an agent; [the skill](skills/folio/SKILL.md) is the build and check loop.
More in [docs/usage.md](docs/usage.md#use-with-ai-agents); rules for changing folio: [AGENTS.md](AGENTS.md).

## How this is built

Most of this code and documentation is written by AI coding agents (Claude Code and others) under the maintainer's
direction. Changes pass the repository's automated checks before they land: tests, lints and a type check. Not every
line is reviewed by a person. The working rules are in [AGENTS.md](AGENTS.md).

## License 📄

Dual licensed under [MIT](https://github.com/evocaslab/folio/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/evocaslab/folio/blob/main/LICENSE-APACHE), at your option ([LICENSE](https://github.com/evocaslab/folio/blob/main/LICENSE)).
