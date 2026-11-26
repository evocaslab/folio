set quiet := true

# List the recipes.
default:
    just --list

# Format the code (fixer).
fmt:
    cargo fmt --all

# The full gate: format check, clippy, docs, tests, cargo-deny, and the fixture page is current.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
    cargo test --workspace
    cargo deny check
    cargo run -q -- build --check fixtures/mentalang
    cargo run -q -- build --check fixtures/composite

# The gate under the name `hq repos-ship` runs.
q-check: check

# Rebuild the committed fixture page.
build-fixture:
    cargo run -q -- build fixtures/mentalang

# Measure the budgets: release binary size, clean release build time, check time after an edit.
budgets:
    scripts/budgets.sh
