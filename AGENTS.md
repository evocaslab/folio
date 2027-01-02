# folio: instructions for AI agents

folio renders one self-contained, offline HTML overview page (tabs: Overview, Brand, Decisions, Open questions) from
YAML and Markdown sources. Design: HQ `docs/design/folio-engine.md` (private HQ repo; summary in README).

## Dev flow

Repo kind: **tooling** (a Rust CLI, installed from a tag with `cargo install --git`). Flow:
[HQ practices/dev-flow.md](https://hq.evocaslab.com/id/P-d3vf1/dev-flow); the model is `docs/architecture/dev-flow`
(Atlas; `atlas check docs/architecture/dev-flow --repo-root .`).

| Tier | Where | What runs |
| --- | --- | --- |
| T0 commit | prek hooks (`.pre-commit-config.yaml`; `prek install` once per clone) | file checks, gitleaks on the staged changes, `cargo fmt --check`, `dev-flow` (`tierline check`) |
| T1 before hand-back | `just check`, `just browser` (by hand; no hook runs them) | fmt, clippy, docs, tests, cargo-deny, fixtures, diagrams current, boundaries; Playwright |
| T2 landing | `ci.yml` on a pull request, required checks `gate` and `browser` | `dev-flow`, fmt, clippy, docs, tests, cargo-deny, generated fixture current, diagrams current, fixture checks, budgets; Playwright. About 2.5 min |
| T3 main | `ci.yml` on push | the same jobs |
| T4 nightly | `nightly.yml`, daily at 02:56 UTC and by hand | the `ci.yml` jobs, the hooks, `gitleaks-history` over the whole git history |

Conformance: dev-flow

- A red T4 blocks the next release tag, never a landing.
- Environments: none. The docs site deploys on push to main (`pages.yml`). Release = an annotated tag `vX.Y.Z` equal to
  the `Cargo.toml` version, which `release.yml` checks, publishes to crates.io (the five crates, trusted publishing) and
  turns into a GitHub release. Publishing is public and permanent: the tag is pushed only on the maintainer's word. The
  smoke is `folio build --check` and `folio check` on the fixtures, already in `just check`. `just release <version>`
  runs the release checks and `just check`, then tags locally; it never pushes, so it publishes nothing.
- Changelog: a user-visible change adds its line under `## 0.1.0 (unreleased)` (the next section after a release) in
  the same commit; the release notes come from it. Internal-only changes are not listed.
- A refusal at commit or landing is fixed at its cause on the branch, then run again. Never `--no-verify` or `SKIP=`,
  never a hand-written push to main; a weakened gate needs a `Gate-change:` line.
- WIP is committed and pushed to the work branch too. An unlanded or WIP branch merges `origin/main` first, then
  continues, and lands only by the dev flow.

## Rules

- Rust workspace by HQ `practices/rust-service.md`: crates `folio-units` (translation-unit files, pure; used by other
  repos, so keep its surface and dependencies small), `folio-core` (model, pure), `folio-render` (HTML, pure),
  `folio-load` (the only crate that touches the file system), `folio` (CLI wiring only). Package names carry the
  `evocaslab-` prefix (`evocaslab-folio-core`, ...); each `[lib] name` keeps the short import name (`folio_core`).
- Deterministic output: same input, same bytes. No `HashMap` in output, sorted walks, LF endings. No time and no env,
  with one exception: the version mark records the build time unless `--reproducible` or `SOURCE_DATE_EPOCH` is set.
- No network at build or run time, no HTTP client crates (`deny.toml` bans them).
- Gate: `just check` (fmt, clippy `-D warnings`, tests, cargo-deny). It must pass before a commit.
- An invented secret under `tests/` or `fixtures/` carries `FAKE` or `EXAMPLE` inside the value (`.gitleaks.toml`),
  so it needs no `.gitleaksignore` line.
- Work in a worktree branch under `.claude/worktrees/`; push right away; land by a pull request after its required checks.
- Backlog items for folio live in the HQ repo (`B-*-folio-*`).
- Using folio (not changing it): `skills/folio/SKILL.md` and `folio agent-help`. A change to a JSON shape updates
  `crates/folio/src/agent_help.txt`, the skill and the README, and bumps `schema_version` when it breaks a reader.
