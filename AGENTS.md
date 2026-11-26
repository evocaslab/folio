# folio: instructions for AI agents

folio renders one self-contained, offline HTML overview page (tabs: Overview, Brand, Decisions, Open questions) from
YAML and Markdown sources. Design: HQ `docs/design/folio-engine.md` (private HQ repo; summary in README).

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
