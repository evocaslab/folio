# Brand book: folio

folio is a command-line tool of EvoCASLab. It has no logo of its own: it carries the lab's umbrella brand
([evocaslab/site `docs/brand.md`](https://github.com/evocaslab/site/blob/main/docs/brand.md)) and is written as the
plain word **folio**. Colours and the name live in [`brand/brand.yaml`](../brand/brand.yaml); no other file defines
them. The pages folio builds carry each project's own brand, never folio's.

## Name

**folio**, always lower-case, in text and in code (`folio build`, `folio-core`). A folio is a sheet or a portfolio of
pages; the tool binds a project's overview into one sheet that opens anywhere.

## Audience

Maintainers who keep a project overview (purpose, brand, decisions, open questions) next to the code, and the AI
agents that keep it current for them.

## Mission

Turn a repo's overview sources (YAML, Markdown, translations, a brand kit) into one self-contained page that opens
anywhere, and check that the page and its sources follow the rules.

## Vision

Every project shows its purpose, brand, decisions and open questions on one page that a reader opens from a file and
an agent keeps current.

## Values

1. **Same bytes.** The same sources always give the same page; a diff means the sources changed.
2. **Offline.** No network at build time or in the page; one file works from `file://`.
3. **Checked, not trusted.** Every rule the page claims is a `folio check` code with a test.
4. **Small.** One binary, no runtime, no service.

## Tagline

One overview page, offline, same bytes every run.

## Voice

Plain and exact, short sentences, no hype. Name the command, the rule code and the file.

| Do | Do not |
| --- | --- |
| "`folio check` reports `link-unresolved` for a link to a missing id" | "a powerful, beautiful documentation platform" |
| Write the name lower-case: folio | Write Folio, FOLIO or a stylised wordmark |

## Logo rules

- folio has no mark. Where a picture is needed (a docs site header, a social card), use the EvoCASLab mark from
  evocaslab/site `public/brand/` unchanged, with the word "folio" next to it in the body font.
- Do not draw a folio-specific logo in this repo: a new mark is made in the HQ brand kit first and copied here.
