#!/usr/bin/env bash
# Fail when a committed fixture diagram differs from what Atlas renders from its model today.
#
# Usage: scripts/diagrams-current.sh [<folder>]    (default: fixtures/diagrams)
#
# Each <folder>/diagrams/<view>.svg must equal, byte for byte, a fresh render of <view> from <folder>/atlas. Needs the
# Atlas release below on PATH; ATLAS names another binary. Exit 0: all current; 1: a diagram differs or its view no
# longer renders (the file and the command that regenerates it are named); 2: nothing could be checked.
set -euo pipefail

version=0.2.0

cd "$(dirname "$0")/.."
atlas="${ATLAS:-evocaslab-atlas}"
folder="${1:-fixtures/diagrams}"

found="$("$atlas" --version 2>/dev/null)" || found="none"
case "$found" in
"evocaslab-atlas $version" | "evocaslab-atlas $version "*) ;;
*)
    echo "diagrams: could not check: '$atlas' must be Atlas $version, found: $found" >&2
    echo "install: cargo install --locked --git https://github.com/evocaslab/atlas --tag v$version evocaslab-atlas" >&2
    exit 2
    ;;
esac

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

shopt -s nullglob
svgs=("$folder"/diagrams/*.svg)
if [ "${#svgs[@]}" -eq 0 ]; then
    echo "diagrams: could not check: no SVG in $folder/diagrams" >&2
    exit 2
fi

problems=0
for svg in "${svgs[@]}"; do
    view="$(basename "$svg" .svg)"
    regenerate="evocaslab-atlas render $view $folder/atlas --format svg --interactive --id-prefix $view -o $svg"
    if ! "$atlas" render "$view" "$folder/atlas" --format svg --interactive --id-prefix "$view" -o "$tmp/$view.svg" >/dev/null; then
        echo "diagrams: $svg: Atlas cannot render view '$view' from $folder/atlas" >&2
        problems=$((problems + 1))
    elif ! cmp -s "$svg" "$tmp/$view.svg"; then
        echo "diagrams: $svg differs from a fresh render; regenerate with:" >&2
        echo "  $regenerate" >&2
        echo "then rebuild the page: cargo run -q -- build $folder" >&2
        problems=$((problems + 1))
    fi
done

[ "$problems" -eq 0 ] || exit 1
echo "ok: ${#svgs[@]} diagrams equal a fresh render"
