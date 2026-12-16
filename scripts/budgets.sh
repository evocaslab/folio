#!/usr/bin/env bash
# Measure folio's budgets and print one line each (design: folio-engine.md, "Budgets").
#
# Usage: scripts/budgets.sh [--enforce]
#
#   binary   stripped release binary size, budget 8 MB
#   build    clean release build, budget 90 s
#   check    `cargo check` after touching one file, budget 10 s
#   page     size of the Mentalang fixture page, budget 400 KB
#   charts   size of the chart fixture page (six charts, two languages, the kit's chart script), budget 200 KB;
#            measured 130 KB (133496 bytes) when the chart block landed
#   diagrams size of the diagram fixture page (two pictures, two languages, one copy of Atlas's script),
#            budget 200 KB; measured 119 KB when the diagram block landed
#
# With --enforce the script exits 1 when a budget is exceeded (CI uses it). It builds into its own target
# directory (target/budgets) so a clean build does not wipe the normal one.
set -euo pipefail

enforce=0
[ "${1:-}" = "--enforce" ] && enforce=1

cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/budgets"
rm -rf "$CARGO_TARGET_DIR"

fail=0
report() { # name value unit limit
  local status=ok
  if [ "$2" -gt "$4" ]; then status=OVER; fail=1; fi
  printf '%-7s %8s %-5s (budget %s) %s\n' "$1" "$2" "$3" "$4" "$status"
}

start=$(date +%s)
cargo build --release --quiet
build_s=$(($(date +%s) - start))

bin_kb=$(($(stat -c %s "$CARGO_TARGET_DIR/release/folio" 2>/dev/null || stat -f %z "$CARGO_TARGET_DIR/release/folio") / 1024))

cargo check --quiet --workspace # warm up: dependencies are compiled once, the budget is the check after an edit
touch crates/folio-core/src/lib.rs
start=$(date +%s)
cargo check --quiet --workspace
check_s=$(($(date +%s) - start))

export SOURCE_DATE_EPOCH=0
"$CARGO_TARGET_DIR/release/folio" build fixtures/mentalang >/dev/null
page_kb=$(($(wc -c <fixtures/mentalang/overview.html) / 1024))
# The committed page: `folio build --check` keeps it current, so it is not rebuilt here.
charts_kb=$(($(wc -c <fixtures/charts/overview.html) / 1024))
diagrams_kb=$(($(wc -c <fixtures/diagrams/overview.html) / 1024))

report binary "$bin_kb" KB 8192
report build "$build_s" s 90
report check "$check_s" s 10
report page "$page_kb" KB 400
report charts "$charts_kb" KB 200
report diagrams "$diagrams_kb" KB 200

if [ "$enforce" = 1 ] && [ "$fail" = 1 ]; then exit 1; fi
