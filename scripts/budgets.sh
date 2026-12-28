#!/usr/bin/env bash
# Measure folio's budgets and print one line each (design: folio-engine.md, "Budgets").
#
# Usage: scripts/budgets.sh [--enforce]
#
#   binary   stripped release binary size, budget 8 MB
#   build    clean release build, budget 90 s; over it, one more clean build and the better time counts
#            (a slow shared runner is not a slower build, evocaslab/folio#62). Still over it, the machine is
#            compared with itself: a branch that changes no build input passes; else the merge base with
#            origin/main (on main: the previous commit) is built twice the same way, and the budget fails only
#            when the branch is more than 15 % slower. A pass over 90 s prints WARN. With no base to compare
#            with (no history, or it does not build) the 90 s limit fails as is.
#   check   `cargo check` after touching one file, budget 10 s
#   page     size of the Zorblat fixture page, budget 400 KB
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

build_limit=90
slack_pct=15
# What `cargo build --release` reads: every `include_str!` points inside crates/.
build_inputs=(crates Cargo.toml Cargo.lock rust-toolchain.toml .cargo)

timed_build() { # [source dir]: one clean release build; sets build_s
  rm -rf "$CARGO_TARGET_DIR"
  local start
  start=$(date +%s)
  (cd "${1:-.}" && cargo build --release --quiet) || return 1
  build_s=$(($(date +%s) - start))
}

best_of_two() { # [source dir]: two clean builds; sets first_s, second_s and build_s (the better one)
  timed_build "${1:-.}" || return 1
  first_s=$build_s
  timed_build "${1:-.}" || return 1
  second_s=$build_s
  if [ "$first_s" -lt "$build_s" ]; then build_s=$first_s; fi
}

base_commit() { # what the build is compared with
  local head base
  head=$(git rev-parse -q --verify 'HEAD^{commit}') || return 1
  base=$(git merge-base HEAD origin/main 2>/dev/null) || return 1
  # On main itself (a push, nightly) the merge base is HEAD: take the previous commit.
  if [ "$base" = "$head" ]; then base=$(git rev-parse -q --verify 'HEAD^1^{commit}') || return 1; fi
  echo "$base"
}

# Called when the better of two builds is over the limit; sets build_status to WARN when that is not the code's
# doing, and leaves it empty (so the limit fails) otherwise.
compare_with_base() {
  local base branch_s=$build_s untracked
  if ! base=$(base_commit); then
    echo "build: no base commit to compare with (needs origin/main and its history); the ${build_limit} s limit stands"
    return
  fi
  untracked=$(git ls-files --others --exclude-standard -- "${build_inputs[@]}")
  if git diff --quiet "$base" -- "${build_inputs[@]}" && [ -z "$untracked" ]; then
    echo "build: no build input differs from ${base:0:10}, so the time is the machine's; warning only"
    build_status=WARN
    return
  fi
  base_src=$(mktemp -d)
  trap 'rm -rf "$base_src"' EXIT
  if ! { git archive "$base" | tar -x -C "$base_src" &&
    CARGO_TARGET_DIR="$PWD/target/budgets-base" best_of_two "$base_src"; }; then
    build_s=$branch_s
    echo "build: the base ${base:0:10} does not build, so nothing to compare with; the ${build_limit} s limit stands"
    return
  fi
  local base_s=$build_s
  build_s=$branch_s
  printf 'build against base %s: branch %s s, base %s s (first %s s, second %s s); over %s %% slower fails\n' \
    "${base:0:10}" "$branch_s" "$base_s" "$first_s" "$second_s" "$slack_pct"
  if [ $((branch_s * 100)) -le $((base_s * (100 + slack_pct))) ]; then build_status=WARN; fi
}

fail=0
report() { # name value unit limit [accepted status when over]
  local status=ok
  if [ "$2" -gt "$4" ]; then
    status=${5:-OVER}
    if [ "$status" = OVER ]; then fail=1; fi
  fi
  printf '%-7s %8s %-5s (budget %s) %s\n' "$1" "$2" "$3" "$4" "$status"
}

build_status=
timed_build
if [ "$build_s" -gt "$build_limit" ]; then
  first_s=$build_s
  timed_build
  printf 'build over %s s: first %s s, second %s s; the better one counts\n' "$build_limit" "$first_s" "$build_s"
  if [ "$first_s" -lt "$build_s" ]; then build_s=$first_s; fi
  if [ "$build_s" -gt "$build_limit" ]; then compare_with_base; fi
fi

bin_kb=$(($(stat -c %s "$CARGO_TARGET_DIR/release/folio" 2>/dev/null || stat -f %z "$CARGO_TARGET_DIR/release/folio") / 1024))

cargo check --quiet --workspace # warm up: dependencies are compiled once, the budget is the check after an edit
touch crates/folio-core/src/lib.rs
start=$(date +%s)
cargo check --quiet --workspace
check_s=$(($(date +%s) - start))

export SOURCE_DATE_EPOCH=0
"$CARGO_TARGET_DIR/release/folio" build fixtures/zorblat >/dev/null
page_kb=$(($(wc -c <fixtures/zorblat/overview.html) / 1024))
# The committed page: `folio build --check` keeps it current, so it is not rebuilt here.
charts_kb=$(($(wc -c <fixtures/charts/overview.html) / 1024))
diagrams_kb=$(($(wc -c <fixtures/diagrams/overview.html) / 1024))

report binary "$bin_kb" KB 8192
report build "$build_s" s "$build_limit" "$build_status"
report check "$check_s" s 10
report page "$page_kb" KB 400
report charts "$charts_kb" KB 200
report diagrams "$diagrams_kb" KB 200

if [ "$enforce" = 1 ] && [ "$fail" = 1 ]; then exit 1; fi
