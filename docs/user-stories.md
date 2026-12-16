# User stories: folio

Reviewed against the code on 2026-11-26.

One entry per goal a person or agent reaches with folio, the Given/When/Then lines that confirm it, and the test
and command that prove it. Status: `built` (every line names a test that exists), `partial`, `planned`, `gap`.

## Index

| Id | Goal | Actor | Status |
| --- | --- | --- | --- |
| US-1 | build one offline overview page from sources | maintainer | built |
| US-2 | know the page and its sources follow the rules | maintainer or CI job | built |
| US-3 | read the check results in a script | agent or CI job | built |
| US-4 | keep translations in step with the English | translator or agent | built |
| US-5 | include a brand kit made elsewhere | maintainer | built |

## US-1: build one offline overview page from sources

```yaml
schema: 1
id: US-1
actor: maintainer
goal: build one offline overview page from sources
why: so that the overview opens anywhere, from a file, with nothing to install or fetch
status: built
accept:
  - gwt: Given a page folder, when folio build --reproducible runs twice, then both runs write the same bytes.
    test: reproducible_builds_give_the_same_bytes_without_a_time
  - gwt: Given a built page, when folio check runs, then it reads the page's version mark back and prints it.
    test: a_build_records_the_time_and_check_reads_the_mark_back
  - gwt: Given the built page, when it is scanned, then it has no network reference outside a link and no external resource.
    test: page_has_no_inline_event_handlers_or_external_resources
  - gwt: Given the committed fixture, when folio build --check runs, then the committed page equals what the sources build.
    test: committed_fixture_output_is_current
proof:
  cmd: folio build fixtures/mentalang
```

## US-2: know the page and its sources follow the rules

```yaml
schema: 1
id: US-2
actor: maintainer or CI job
goal: know the page and its sources follow the rules
why: so that a broken link, a stale page or a missing translation is caught before it is merged
status: built
accept:
  - gwt: Given the committed fixtures, when folio check runs, then it finds nothing and exits 0.
    test: committed_fixtures_pass_every_check
  - gwt: Given a page with a link to a missing id, when folio check runs, then it reports link-unresolved and exits 1.
    test: link_unresolved_fails_on_a_link_to_a_missing_id_and_passes_on_a_real_one
  - gwt: Given an edited committed page, when folio check runs, then it reports output-stale.
    test: output_stale_fails_on_an_edited_page
proof:
  cmd: folio check fixtures/composite
```

## US-3: read the check results in a script

```yaml
schema: 1
id: US-3
actor: agent or CI job
goal: read the check results in a script
why: so that a tool acts on each finding by its code without scraping text
status: built
accept:
  - gwt: Given a page with findings, when folio check --format json runs, then each line is one object with code, path, message and schema_version.
    test: deny_pattern_fails_on_a_match_and_passes_without_one
  - gwt: Given an agent, when folio agent-help runs, then it prints the commands, exit codes and JSON shapes on one page.
    test: agent_help_names_every_command_and_the_json_contract
proof:
  cmd: folio check --format json fixtures/mentalang
```

## US-4: keep translations in step with the English

```yaml
schema: 1
id: US-4
actor: translator or agent
goal: keep translations in step with the English
why: so that an English edit shows exactly which translations to redo, and nothing else is lost
status: built
accept:
  - gwt: Given a schema-2 page, when one English paragraph is edited, then exactly its units become stale.
    test: an_edited_english_paragraph_makes_exactly_its_units_stale
  - gwt: Given stale units, when folio i18n todo --json output gets a text per entry and goes to folio i18n set, then the units are current.
    test: todo_and_set_round_trip
  - gwt: Given a new section inserted in the English, when folio i18n update runs, then every other section keeps its units.
    test: update_keeps_the_units_of_every_section_when_a_section_is_inserted
proof:
  cmd: folio i18n todo fixtures/mentalang --lang uk --json
```

## US-5: include a brand kit made elsewhere

```yaml
schema: 1
id: US-5
actor: maintainer
goal: include a brand kit made elsewhere
why: so that the brand tab shows the real kit without copying its markup by hand
status: built
accept:
  - gwt: Given a fragment whose source changed, when the page loads, then the load fails naming the fragment.
    test: stale_source_hash_fails_naming_the_fragment
  - gwt: Given a fragment with a script, when the page loads, then the load fails.
    test: script_in_a_fragment_fails
  - gwt: Given the composite fixture, when it is built, then each font file is inlined once.
    test: each_font_file_is_inlined_once
proof:
  cmd: folio build --check fixtures/composite
```
