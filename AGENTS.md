# folio: instructions for AI agents

folio renders one self-contained, offline HTML overview page (tabs: Overview, Brand, Decisions, Open questions) from
YAML and Markdown sources. Design: HQ `docs/design/folio-engine.md` (private HQ repo; summary in README).

## Dev flow

Repo kind: **tooling** (a Rust CLI, installed from a tag with `cargo install --git`). Flow:
[HQ dev-flow](https://github.com/evocaslab/hq/blob/main/practices/dev-flow.md); the model is `docs/architecture/dev-flow`
(Atlas; `atlas check docs/architecture/dev-flow --repo-root .`).

| Tier | Where | What runs |
| --- | --- | --- |
| T0 commit | `just check` by the Gate rule below (no hook yet) | fmt, clippy, docs, tests, cargo-deny, fixtures, boundaries |
| T1 push | `just check`, `just browser` | the whole gate plus the Playwright fixture tests before hand-back |
| T2 landing | `ci.yml` on a pull request, required checks `gate` and `browser` | the same two, about 2.5 min; `repos-ship-pr` lands on them |
| T3 main | `ci.yml` on push | the same; folio has no heavy e2e, so nothing moves to T3 or T4 |
| T4 nightly | none | not needed; mutation or audits would go here |

- Environments: none. The docs site deploys on push to main (`pages.yml`). Release = an annotated tag `vX.Y.Z` equal to
  the `Cargo.toml` version, which `release.yml` checks and turns into a GitHub release; users build from the tag. The
  smoke is `folio build --check` and `folio check` on the fixtures, already in `just check`; no separate release recipe.
- Changelog: a user-visible change adds its line under `## 0.1.0 (unreleased)` (the next section after a release) in
  the same commit; the release notes come from it. Internal-only changes are not listed.

## Rules

- Rust workspace by HQ `practices/rust-service.md`: crates `folio-core` (model, pure), `folio-render` (HTML, pure),
  `folio-load` (the only crate that touches the file system), `folio` (CLI wiring only). Package names carry the
  `evocaslab-` prefix (`evocaslab-folio-core`, ...); each `[lib] name` keeps the short import name (`folio_core`).
- Deterministic output: same input, same bytes. No time, no env, no `HashMap` in output, sorted walks, LF endings.
- No network at build or run time, no HTTP client crates (`deny.toml` bans them).
- Gate: `just check` (fmt, clippy `-D warnings`, tests, cargo-deny). It must pass before a commit.
- Work in a worktree branch under `.worktrees/`; land to `main` after the gate; push right away.
- Backlog items for folio live in the HQ repo (`B-*-folio-*`).
- Using folio (not changing it): `skills/folio/SKILL.md` and `folio agent-help`. A change to a JSON shape updates
  `crates/folio/src/agent_help.txt`, the skill and the README, and bumps `schema_version` when it breaks a reader.
