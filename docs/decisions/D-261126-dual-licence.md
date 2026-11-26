---
id: D-261126-dual-licence
status: accepted
date: 2026-11-26
reopen_when: a dependency or a contributor agreement needs a licence other than MIT or Apache-2.0
---

# folio is dual licensed MIT OR Apache-2.0

## Context

folio was `UNLICENSED` while it was private. Going public (HQ `just repos-public-ready`, request R-2611261911-e5b4)
needs a licence file. The engine's other design decisions are older and live in HQ `docs/design/folio-engine.md`
(private); this is the first record kept in the repo. The other public Rust repos of EvoCASLab (keel, anchor) use the Rust
ecosystem's usual pair.

## Drivers

- Anyone may use, change and ship folio, in open or closed projects.
- A patent grant for users, as Apache-2.0 gives.
- The same terms as the lab's other Rust crates, so one `deny.toml` allow-list fits all.

## Considered options

| Option | Fits the drivers | Cost | Hard to undo | Evidence |
| --- | --- | --- | --- | --- |
| **MIT OR Apache-2.0, the user picks** (chosen) | yes | two licence files | yes, once others rely on it | keel and anchor `LICENSE`; HQ research `2026-11-23-public-repo-licences.md` |
| MIT only | no patent grant | one file | yes | - |
| Stay `UNLICENSED` | no: a public repo nobody may use | none | no | - |

## Decision

In the context of making folio public, facing users who need clear terms and a patent grant, we chose the dual
`MIT OR Apache-2.0` licence over MIT alone or no licence, to match the Rust ecosystem and the lab's other crates,
accepting two licence files and the Apache notice terms for contributions.

## Consequences

- Good: users pick the licence that suits them; folio fits any project's cargo-deny allow-list.
- Bad: a later switch to another licence needs every contributor's consent.

## Confirmation

`Cargo.toml` `license = "MIT OR Apache-2.0"`; `LICENSE`, `LICENSE-MIT` and `LICENSE-APACHE` at the root; HQ
`just repos-public-ready folio` line `license-readme`.
