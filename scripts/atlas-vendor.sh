#!/usr/bin/env bash
# Vendor the script and style of Atlas's interactive SVG into crates/folio-core/assets/atlas/.
#
# Usage: scripts/atlas-vendor.sh <revision> <clone of atlas>
#
# Copies interactive.{js,css} and the licences as they are at <revision>, and writes MANIFEST (the commit, then
# `<sha256>  <file>` lines). A unit test of folio-core fails when a vendored file no longer matches. folio allows no
# other script in a diagram, so SVGs must be rendered by an Atlas with this same script. This is a development step:
# it reads a local clone only.
set -euo pipefail

if [ "$#" -ne 2 ]; then
    sed -n '2,10p' "$0"
    exit 2
fi
source_repo="$2"
commit="$(git -C "$source_repo" rev-parse --verify "$1^{commit}")"
dest="$(cd "$(dirname "$0")/.." && pwd)/crates/folio-core/assets/atlas"
mkdir -p "$dest"

sha() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

for file in interactive.css interactive.js; do
    git -C "$source_repo" show "${commit}:crates/diagram/src/flow/${file}" >"$dest/$file"
done
for file in LICENSE-APACHE LICENSE-MIT; do
    git -C "$source_repo" show "${commit}:${file}" >"$dest/$file"
done
{
    echo "commit $commit"
    # The revision as asked for: a release tag, which folio-core's ATLAS_RELEASE must name.
    echo "release $1"
    for file in LICENSE-APACHE LICENSE-MIT interactive.css interactive.js; do
        echo "$(sha "$dest/$file")  $file"
    done
} >"$dest/MANIFEST"
echo "vendored atlas ${commit} into crates/folio-core/assets/atlas/"
