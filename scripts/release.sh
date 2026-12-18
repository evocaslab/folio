#!/usr/bin/env bash
# Cut a release: an annotated tag vX.Y.Z on main (release.yml turns a pushed tag into a GitHub release).
# Usage: scripts/release.sh <version> [push]
#   <version>  e.g. 1.2.0, no "v"; must equal the version in Cargo.toml
#   push       also push the tag to origin (without it the tag stays local)
# Steps: clean tree on main, main equals origin/main, tag free, version matches, a dated CHANGELOG.md section
# "## <version>" (not "(unreleased)"), the full gate, then `git tag -a`. Tags are never moved or deleted.
set -euo pipefail

usage() {
    sed -n '2,7s/^# \{0,1\}//p' "${0}" >&2
    exit 2
}

fail() {
    echo "release: ${1}" >&2
    exit 1
}

[[ "${1:-}" == -h || "${1:-}" == --help || -z "${1:-}" ]] && usage

version="${1}"
push="${2:-}"
[[ "${push}" == "" || "${push}" == push ]] || usage
[[ "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "'${version}' is not a version like 1.2.0"
tag="v${version}"

cd "$(git rev-parse --show-toplevel)"
manifest="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[[ "${version}" == "${manifest}" ]] || fail "${version} differs from Cargo.toml version ${manifest}"
status="$(git status --porcelain)"
[[ -z "${status}" ]] || fail "the working tree is not clean"
branch="$(git rev-parse --abbrev-ref HEAD)"
[[ "${branch}" == main ]] || fail "on ${branch}, release from main"
git fetch --quiet origin main
head="$(git rev-parse HEAD)"
landed="$(git rev-parse FETCH_HEAD)"
[[ "${head}" == "${landed}" ]] || fail "main differs from origin/main"
if git rev-parse -q --verify "refs/tags/${tag}" >/dev/null; then
    fail "tag ${tag} already exists"
fi
pattern="^## ${version//./\\.}( |$)"
heading="$(grep -E -m 1 "${pattern}" CHANGELOG.md || true)"
[[ -n "${heading}" && "${heading}" != *unreleased* ]] || fail "CHANGELOG.md has no released '## ${version}' section"

just check

git tag -a "${tag}" -m "Release ${tag}"
echo "release: created tag ${tag} on ${head}"
if [[ "${push}" == push ]]; then
    git push origin "${tag}"
    echo "release: pushed ${tag}"
else
    echo "release: not pushed (git push origin ${tag})"
fi
