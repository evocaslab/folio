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
    cargo run -q -- build --check fixtures/zorblat
    cargo run -q -- build --check fixtures/composite
    cargo run -q -- build --check fixtures/minimal
    cargo run -q -- build --check fixtures/charts
    cargo run -q -- build --check fixtures/diagrams
    cargo run -q -- build --check fixtures/folds
    cargo run -q -- check fixtures/zorblat
    cargo run -q -- check fixtures/composite
    cargo run -q -- check fixtures/minimal
    cargo run -q -- check fixtures/charts
    cargo run -q -- check fixtures/diagrams
    cargo run -q -- check fixtures/folds
    cargo run -q -- build --check fixtures/site --site fixtures/site/public
    cargo run -q -- check fixtures/site --site fixtures/site/public
    # folio's own docs site (docs/site/, published by pages.yml) stays current with README.md
    cargo run -q -- build --check . --site docs/site
    cargo run -q -- check . --site docs/site
    # committed fixture diagrams equal a fresh Atlas render (needs Atlas, see needs.yaml)
    scripts/diagrams-current.sh
    scripts/boundaries.sh
    uvx reuse@6.2.0 lint

# The gate under the name `hq repos-ship` runs.
q-check: check

# Tag vX.Y.Z from a gate-green, landed main; local only (pushing the tag publishes, by hand).
release version:
    scripts/release.sh "{{ version }}"

# Crate boundaries: folio-core and folio-render pure, only folio-load touches files (also run by `dossier check`).
boundaries:
    scripts/boundaries.sh

# Ommascan static scan, public preset (Semgrep, osv, gitleaks, zizmor); needs `ommascan` on PATH and OMMASCAN_RULES set.
q-ommascan:
    OMMASCAN_SEMGREP="${OMMASCAN_SEMGREP:-uvx --from semgrep semgrep}" ommascan scan static . --rules "${OMMASCAN_RULES:?set OMMASCAN_RULES to the ommascan rules directory}" --preset public --fail-on medium

# Browser tests of the fixture pages (Playwright, axe); needs Node and pnpm, CI runs them as the `browser` job.
browser:
    cd tests/browser && pnpm install --frozen-lockfile && pnpm exec playwright install chromium && pnpm test

# Rebuild the committed fixture page.
build-fixture:
    #!/usr/bin/env bash
    set -euo pipefail
    export SOURCE_DATE_EPOCH=0
    cargo run -q -- build fixtures/zorblat

# Measure the budgets: release binary size, clean release build time, check time after an edit.
budgets:
    scripts/budgets.sh
