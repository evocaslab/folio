#!/usr/bin/env bash
# Check the crate boundaries of AGENTS.md: folio-core and folio-render stay pure, only folio-load touches files.
#
# Usage: scripts/boundaries.sh
#
#   deps   folio-units depends on no folio crate; folio-core only on folio-units; folio-render and folio-load only on
#          folio-core
#   io     no std::fs, std::env or clock (SystemTime, Instant) in the src of folio-units, folio-core or folio-render
#
# One line per problem, then exit 1; prints "ok: ..." and exits 0 when clean. Run by `dossier check` (boundaries)
# and `just boundaries`. No network, no build: text matching over the manifests and sources.
set -euo pipefail

cd "$(dirname "$0")/.."
problems=0

# folio crates a manifest depends on, one per line (packages are named `evocaslab-folio-*`).
folio_deps() {
    grep -oE '^evocaslab-folio-[a-z]+' "$1" | sed 's/^evocaslab-//' || true
}

check_deps() {
    local crate="$1" allowed="$2" dep
    for dep in $(folio_deps "crates/${crate}/Cargo.toml"); do
        if [ "$dep" != "$allowed" ]; then
            echo "deps: ${crate} depends on ${dep} (allowed: ${allowed:-none})"
            problems=$((problems + 1))
        fi
    done
}

check_deps folio-units ""
check_deps folio-core folio-units
check_deps folio-render folio-core
check_deps folio-load folio-core

for crate in folio-units folio-core folio-render; do
    if hits="$(grep -rnE 'std::fs|std::env|\bfs::|\benv::(var|args)|SystemTime|Instant::' "crates/${crate}/src")"; then
        while IFS= read -r line; do
            echo "io: ${line}"
            problems=$((problems + 1))
        done <<<"$hits"
    fi
done

if [ "$problems" -gt 0 ]; then
    echo "${problems} boundary problem(s)" >&2
    exit 1
fi
echo "ok: folio-units, folio-core and folio-render are pure; only folio-load touches files"
