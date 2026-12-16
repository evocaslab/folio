set quiet := true

# List the recipes.
default:
    just --list

# Format the code (fixer).
fmt:
    cargo fmt --all

# The full gate: fmt, clippy, docs, tests, cargo-deny, fixture pages current and passing folio check, boundaries.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
    cargo test --workspace
    cargo deny check
    cargo run -q -- build --check fixtures/mentalang
    cargo run -q -- build --check fixtures/composite
    cargo run -q -- build --check fixtures/minimal
    cargo run -q -- build --check fixtures/charts
    cargo run -q -- build --check fixtures/diagrams
    cargo run -q -- check fixtures/mentalang
    cargo run -q -- check fixtures/composite
    cargo run -q -- check fixtures/minimal
    cargo run -q -- check fixtures/charts
    cargo run -q -- check fixtures/diagrams
    scripts/boundaries.sh

# The gate under the name `hq repos-ship` runs.
q-check: check

# Crate boundaries: folio-core and folio-render pure, only folio-load touches files (also run by `dossier check`).
boundaries:
    scripts/boundaries.sh

# Bulwark static scan, public preset (Semgrep, osv, gitleaks, zizmor); needs `bulwark` on PATH and BULWARK_RULES set.
q-bulwark:
    BULWARK_SEMGREP="${BULWARK_SEMGREP:-uvx --from semgrep semgrep}" bulwark scan static . --rules "${BULWARK_RULES:?set BULWARK_RULES to the bulwark rules directory}" --preset public --fail-on medium

# Browser tests of the fixture pages (Playwright, axe); needs Node and pnpm, CI runs them as the `browser` job.
browser:
    cd tests/browser && pnpm install --frozen-lockfile && pnpm exec playwright install chromium && pnpm test

# Rebuild the committed fixture page.
build-fixture:
    #!/usr/bin/env bash
    set -euo pipefail
    export SOURCE_DATE_EPOCH=0
    cargo run -q -- build fixtures/mentalang

# Measure the budgets: release binary size, clean release build time, check time after an edit.
budgets:
    scripts/budgets.sh
