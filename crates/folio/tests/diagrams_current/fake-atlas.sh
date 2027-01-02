#!/usr/bin/env bash
# A stand-in for `evocaslab-atlas` in tests/diagrams_current.rs: the "picture" of a view is its name and the model.
set -euo pipefail

if [ "$1" = --version ]; then
    echo "evocaslab-atlas ${FAKE_ATLAS_VERSION:-0.2.0} (fake)"
    exit 0
fi

# render <view> <atlas-dir> ... -o <out>
view="$2"
model="$3"
out="${!#}"
printf '<svg>%s %s</svg>\n' "$view" "$(cat "$model/model")" >"$out"
