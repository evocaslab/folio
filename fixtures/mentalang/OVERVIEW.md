# Mentalang: overview (brand and reasoning)

- **What:** a phone-first web app that helps people think in a new language through short daily sessions of 5 to 15 minutes.
- **For whom:** Russian- and Ukrainian-speaking teenagers (14+) and adults, both first and equal; the interface ships in Ukrainian, Russian and English.
- **Status:** brand draft, overview v2. Name availability is unknown. The live logo and the live palette are not picked yet.
- **Decided:** spelling Mentalang and the tagline (the default of hq#190, applied), the audience, amber as decoration only, Inter for text, one Latin wordmark for every language.
- **Needs your answer:** hq#190 (the spelling and tagline default stands from 2026-12-01), the logo pick (default R), the palette pick (default: the current one), the first-visit locale rule, DNS, GitHub and npm placeholders, trademark search.

## 1. What the product is

A language-learning web app. Audience: Russian- and Ukrainian-speaking adults and teenagers (14+), both first, learning
English first and other languages later; phone-first sessions of 5 to 15 minutes. Interface languages: Ukrainian and
Russian, equal, plus English (R-2611241555-ef2d; audience wording R-2611241923-3477). Ukrainian is not "the" language of
the product any more. Which language a first-time visitor sees is an open question: the proposed default is the browser
language, falling back to Ukrainian, then Russian, then English. Working codename `linguasensei`, repo
`Butunex/linguasensei`; the codename stays out of user-facing text. The app and the brand belong to a client project;
the production domain is the client's `mentalang.com`.

Mission: help learners think in a new language through short daily practice that builds recall and understanding, not
streaks for their own sake. Values: understanding over memorising, calm focus, honest progress, respect for the
learner's language, small and steady.

## 2. The name

- **Spelling: Mentalang**, one word, written exactly like the domain. Reason: the domain fixes what users type; org,
  package and store names must be one string. "Mental lang" survives only as the explanatory form ("short for mental
  language"). Alternatives rejected: "Mental lang" (two forms to maintain), "MentalLang" (looks like a programming
  language). This is the default of hq#190, applied on the maintainer's go-ahead (R-2611241603-7227); the issue is still
  open.
- **Tagline: "Think in the language."** (uk: Думайте мовою., ru: Думайте на языке.) Short, states the mission, works in
  all three languages. The Ukrainian and Russian lines are equal; neither is the translation of the other. Rejected:
  "Learn it until you stop translating", "A calm way to a language".
- **Wordmark:** the name is Latin and the same in every language, so there is no Ukrainian-first or Russian-first
  wordmark variant (closed, R-2611241923-3477).
- **Meaning:** "mental" (of the mind) plus "lang" (language). A language lives as a mental model, not a list of rules.
- **The "Mental" risk:** the word prefixes many mental-health apps. Copy therefore never uses medical or psychology
  terms, the store category is language learning, and the one-word spelling plus the "lang" half keep it apart. This is
  not a legal finding.
- **Availability: unknown.** `mentalang.com` is the client's (given, not checked). Other domains, GitHub org, npm,
  crates.io, PyPI, app stores, social handles and trademark were never verified (search with no hit is only weak
  evidence). Trademark is never claimed clear; classes 9, 41, 42 are for the maintainer or counsel. Nothing in this
  overview says the name is clear.

## 3. The mark

Two marks exist. This page shows the new one.

- **New base, default shown here: R.** The maintainer's own monogram: an M standing on an L, so the foot of the M is the
  L of LANG. The stacked lockup reads Mental over LANG with the foot shared. Three redrawn candidates: P (faithful
  clean-up), Q (heavier, for small sizes), R (Q plus one amber spark in the round bite on top of the M; the spark is
  decoration and never sits on text). R is only the default shown. The live pick is still open
  (`B-261124-mentalang-logo-ml-pick`).
- **Kit files today** are still the earlier mark: a rounded speech bubble with an inward tail and one amber dot. They
  change when the pick is applied.
- Flat two-colour fills on a square grid; the mono mark uses `currentColor`. At 16 px the amber dot is one pixel, so the
  kit favicon would use Q's drawing; this page's tab icon uses R.
- Clear space and minimum sizes are not re-measured for the new mark yet. Do not stretch, outline, shadow, or write
  "MentaLang".

## 4. Colour

| Role | Light | Dark | Rule |
| --- | --- | --- | --- |
| Paper | `#FAF8F3` | `#12162A` | page background |
| Ink | `#1B2540` | `#ECEEF8` | body text, AAA on paper |
| Primary (ink indigo) | `#3846B8` | `#9AA6FF` | buttons, links, the mark; 7.2:1 on paper in light |
| Amber (spark) | `#E8941A` | `#F5B14A` | decoration only, never text: 2.3:1 on paper in light (computed) |
| Error | `#B3322B` | `#FF7469` | dark value changed from `#FF8A80`, too close to success green under protanopia |

Indigo reads as calm focus, amber as the moment of understanding. Colour is never the only signal. The pairs and ratios
are declared in `brand.yaml` and checked by `brandforge check`. Two alternative palettes, A (deeper ink indigo) and B
(teal), with computed contrast and colour-blind numbers, are on the Brand tab; the switcher there previews them on this
page. The current palette stays the default until the pick (`B-261124-mentalang-palette-pick`).

## 5. Type

**Inter** for text: OFL-1.1, Latin and Cyrillic (`ї є і ґ ё ы э`), self-hosted, no third-party font request on a
learner's page. **Manrope** is named for the wordmark and headings (semibold, package default over Onest) but its files
are not bundled yet; the lockup text falls back to Inter. Outline the wordmark or add Manrope files before print or
store use.

## 6. Voice

A patient, clear coach: warm, concrete, short sentences. Ukrainian and Russian address the learner formally ("ви",
"вы"); both follow their own plural and date rules.

| Do | Don't |
| --- | --- |
| "Not quite. Here is why, and one more try." | shame, guilt, streak pressure |
| "Your progress is safe." on an error | exclamation chains, hype, slang in system messages |
| explain a term in one line | medical or psychology wording (the "Mental" risk) |
| Ukrainian and Russian plural and date rules | copied English formats, machine-translation smell |

## 7. Decisions log

| Date | Decision | Rejected | Reason | Source |
| --- | --- | --- | --- | --- |
| 2026-11-24 | Name is "Mental lang", codename `linguasensei` retired from user text | keep the codename | not the product name | R-2611241544-54ca; `docs/backlog/B-261124-mental-lang-brand-book.md` |
| 2026-11-24 | Domain `mentalang.com` is given (client) | check or register it as a candidate | client domain | R-2611241548-28d5; same item |
| 2026-11-24 | Interface and book languages: en, uk, ru | uk and en only | maintainer's request | R-2611241555-ef2d; same item |
| 2026-11-24 | Spelling Mentalang | Mental lang, MentalLang | matches domain and handles | brand-package.md section 1; hq#190; R-2611241603-7227 |
| 2026-11-24 | Tagline "Think in the language." | two other options | short, states the mission | brand-package.md section 6 |
| 2026-11-24 | Audience is Russian- and Ukrainian-speaking, both first and equal | Ukrainian-speaking only | maintainer's correction | R-2611241923-3477 |
| 2026-11-24 | One Latin wordmark for every language | a Ukrainian-first variant | both languages are equal; the name is Latin | R-2611241923-3477 |
| 2026-11-24 | The maintainer's ML monogram is the base of the new mark; R is the default shown | bubble candidates A, B, C as the base | maintainer's own drawing | R-2611241840-0e46; `B-261124-mentalang-logo-ml-pick` |
| 2026-11-24 | Amber is decoration only | amber text | 2.3:1 on paper | brand.yaml, BRAND.md |
| 2026-11-24 | Dark error `#FF7469` | `#FF8A80` | colour-vision check | BRAND.md |
| 2026-11-24 | Dark variants generated by brandforge | `prefers-color-scheme` in the SVG | HQ's svgo hook strips it | brand-package.md section 9 |
| 2026-11-24 | Inter text, Manrope wordmark | Onest | default; render test pending | brand-package.md section 8 |
| 2026-11-24 | Availability stays `unknown` | claim "clear" | only weak evidence | brand-package.md section 11 |

## 8. Open questions

Every row has a default that applies if nobody answers, and the date it takes effect. A row without a date has none
set: it stays open and its default keeps being used.

| Question | Status | Default if no answer | Takes effect |
| --- | --- | --- | --- |
| **hq#190**: confirm spelling Mentalang and tagline "Think in the language." | open, no answer recorded | option 1 and tagline 1 (already applied) | **2026-12-01**, by the issue; asked 2026-11-24 |
| Logo pick among the ML candidates P, Q, R, and whether the amber spark stays | open, `B-261124-mentalang-logo-ml-pick` | R, with the stacked lockup shown | no date set |
| Palette pick: current, A (deeper ink indigo) or B (teal) | open, `B-261124-mentalang-palette-pick` | the current palette | no date set |
| Which language a first-time visitor sees | open, new | the browser language, falling back to uk, then ru, then en | no date set |
| Native review of the Russian and Ukrainian product copy, tagline included | open | none recorded | no date set |
| hq#190: who holds `mentalang.com` DNS and which subdomains may be created | open, no answer recorded | none recorded | no date set; asked 2026-11-24 |
| hq#190: claim the GitHub org and npm scope as placeholders | open, no answer recorded | none recorded | no date set; asked 2026-11-24 |
| hq#190: who runs the trademark search | open, no answer recorded | none recorded | no date set; asked 2026-11-24 |
| Manrope files or an outlined wordmark, before print or store use | open | the lockup text falls back to Inter | before print or store use |

- Not yet built: PNG and ICO sizes, dark preview, hero and social images, the subdomain scheme file (the scheme itself is
  in package section 10: app, api, docs, status, cdn, auth, staging, mail under `mentalang.com`), and a brand book that
  shows the new logo and real Russian text (it is generated by brandforge, which is not installed on this machine).

## 9. Where everything is

All paths under `docs/design/` in the HQ repo.

| What | File |
| --- | --- |
| Brand package (research, 12 sections) | `brand/mentalang/brand-package.md` |
| Kit text, English and Ukrainian | `tool-brands/mentalang/BRAND.md` |
| Source of truth: colours, fonts, texts, assets, development items | `tool-brands/mentalang/brand.yaml`, `brand.config.json` |
| Mark, lockup, mono mark, favicon (current files) | `tool-brands/mentalang/logo-mark.svg`, `logo-full.svg`, `logo-mark-mono.svg`, `favicon.svg` |
| New ML mark candidates (original, P, Q, R) and R's lockups, badge, animation | `tool-brands/mentalang/variants/ml/` |
| Brand book (built page) | `tool-brands/mentalang/brand-book.html` |
| This overview | `tool-brands/mentalang/OVERVIEW.md`, `OVERVIEW.uk.md`, `OVERVIEW.ru.md`, `overview.html` |
| Backlog: finish the book | `docs/backlog/B-261124-mentalang-brandbook.md` |
| Backlog: brand book in the app repo | `docs/backlog/B-261124-mental-lang-brand-book.md` |
| Backlog: apply the logo pick | `docs/backlog/B-261124-mentalang-logo-ml-pick.md` |
| Backlog: apply the palette pick | `docs/backlog/B-261124-mentalang-palette-pick.md` |
