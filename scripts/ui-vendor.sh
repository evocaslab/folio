#!/usr/bin/env bash
# Vendor the framework-free layer of the shared UI kit at a tag into crates/folio-render/assets/ui/.
#
# Usage: scripts/ui-vendor.sh <tag> [<clone or URL of the kit>]
#
# Copies src/static/{ui,chart,appearance}.{css,js}, src/static/theme-init.js, LICENSE and the chart fixtures, checks the assets against the kit's own
# static/manifest.json of that tag, and writes MANIFEST (the tag, then `<sha256>  <file>` lines). A unit test of
# folio-render fails when a vendored file no longer matches. This is a development step: the build and the run of
# folio use the committed copies and touch no network.
set -euo pipefail

if [ "$#" -lt 1 ] || [ "$1" = "-h" ] || [ "$1" = "--help" ]; then
    sed -n '2,9p' "$0"
    exit 2
fi
tag="$1"
source_repo="${2:-https://github.com/evocaslab/ui.git}"
dest="$(cd "$(dirname "$0")/.." && pwd)/crates/folio-render/assets/ui"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git clone --quiet --depth 1 --branch "$tag" "$(if [ -d "$source_repo" ]; then
    echo "file://$(cd "$source_repo" && pwd)"
else
    echo "$source_repo"
fi)" "$tmp/kit" 2>/dev/null || {
    echo "ui-vendor: cannot clone tag ${tag} of ${source_repo}" >&2
    exit 1
}

sha() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

assets=(appearance.css appearance.js chart.css chart.js theme-init.js ui.css ui.js)
for file in "${assets[@]}"; do
    hash="$(sha "$tmp/kit/src/static/$file")"
    grep -q "\"$hash\"" "$tmp/kit/src/static/manifest.json" || {
        echo "ui-vendor: $file of $tag does not match the kit's static/manifest.json" >&2
        exit 1
    }
done

# The chart renderer's contract: folio's Rust drawing is tested against these, byte for byte.
fixtures=()
for kind in bar grouped-bar line scatter time-series labels-fit labels-skip; do
    for ext in json svg table.html; do
        fixtures+=("chart-fixtures/$kind.$ext")
    done
done

mkdir -p "$dest/chart-fixtures"
for file in "${assets[@]}"; do
    cp "$tmp/kit/src/static/$file" "$dest/"
done
cp "$tmp/kit/LICENSE" "$dest/"
for file in "${fixtures[@]}"; do
    cp "$tmp/kit/src/chart/fixtures/${file#chart-fixtures/}" "$dest/$file"
done
{
    echo "tag $tag"
    for file in LICENSE "${assets[@]}" "${fixtures[@]}"; do
        echo "$(sha "$dest/$file")  $file"
    done
} >"$dest/MANIFEST"
echo "vendored $tag into crates/folio-render/assets/ui/"
