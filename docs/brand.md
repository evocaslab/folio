# Brand book: folio

folio is a command-line tool of EvoCASLab. Its logo is a generated letter mark in the family colours: it carries the
lab's umbrella brand and writes its name in lower case. Colours and the name live in
[`brand/brand.yaml`](../brand/brand.yaml); no other file defines them. The pages folio builds carry each project's own
brand, never folio's.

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

The logo is a generated letter mark: the letters FO on a leaf shape in the family accent colour, and the letter F
alone at small sizes. Nobody drew it: [brandforge](https://github.com/evocaslab/brandforge) makes it, the wordmark,
the icons and the colour tokens in [`brand/generated/`](../brand/generated/) from the `mark:` line of
[`brand/brand.yaml`](../brand/brand.yaml). After a change there, run `brandforge build .` and commit what it wrote.
This needs a brandforge that knows `mark:` (0.4.0 or a build from its main branch).

- The family colours are shared with the sibling libraries; the letters and the shape are folio's own.
- Do not draw another logo by hand in this repo. A drawn mark, if one is ever wanted, is added as a master in
  `brand.yaml` and replaces the generated one.
