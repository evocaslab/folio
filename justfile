set quiet := true

# List the recipes.
default:
    just --list

# Format the code (fixer).
fmt:
    cargo fmt --all

# The full gate: format check, clippy, docs, tests, cargo-deny, the fixture pages are current and pass folio check.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
    cargo test --workspace
    cargo deny check
    cargo run -q -- build --check fixtures/mentalang
    cargo run -q -- build --check fixtures/composite
    cargo run -q -- check fixtures/mentalang
    cargo run -q -- check fixtures/composite

# The gate under the name `hq repos-ship` runs.
q-check: check

# Browser tests of the fixture pages (Playwright, axe); needs Node and pnpm, CI runs them as the `browser` job.
browser:
    cd tests/browser && pnpm install --frozen-lockfile && pnpm exec playwright install chromium && pnpm test

# Rebuild the committed fixture page.
build-fixture:
    cargo run -q -- build fixtures/mentalang

# Measure the budgets: release binary size, clean release build time, check time after an edit.
budgets:
    scripts/budgets.sh
