# Security policy

## Supported versions

Only the latest release on `main` gets fixes. Older tags are not patched; upgrade to the latest one.

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private vulnerability reporting instead:
**Security** tab of this repository, then **Report a vulnerability**.

Include what you found, how to reproduce it, and the version (tag or commit). You get a first answer within 7 days.
A confirmed issue is fixed in a new release, and the advisory names you unless you ask otherwise.

## Scope

folio reads YAML and Markdown from a spec folder and writes one HTML page; it makes no network calls, and only
`folio-load` touches files (`scripts/boundaries.sh` enforces this). In scope: spec input that makes the generated page
run unexpected script or load outside resources, or makes folio read or write outside the spec folder. The page's
content security policy allows only the inline scripts folio wrote, by their hashes. In a git checkout `folio-load` runs
`git` read-only in the spec folder to record the commit and the origin repository (without credentials) in the page.
