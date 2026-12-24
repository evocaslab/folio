# Zorblat: overview (brand and reasoning)

- **What:** a phone-first web app that helps people keep houseplants alive through short check-ins of 2 to 5 minutes.
- **For whom:** people who keep plants at home, beginners first; the interface ships in Ukrainian, Russian and English.
- **Status:** brand draft, overview v2. Name availability is unknown. The live logo and the live palette are not picked yet.
- **Decided:** spelling Zorblat and the tagline (the default, applied), the audience, orange as decoration only, Inter for text, one Latin wordmark for every language.
- **Needs your answer:** the spelling and tagline default (it stands from 2026-12-01), the logo pick (default Leaf), the palette pick (default: the current one), the first-visit locale rule, DNS, package placeholders, trademark search.

## 1. What the product is

A plant-care journal. Audience: people who keep houseplants at home, beginners first; watering and light reminders
first and pest notes later; phone-first check-ins of 2 to 5 minutes. Interface languages: Ukrainian and Russian, equal,
plus English. No one language is "the" language of the product. Which language a first-time visitor sees is an open
question: the proposed default is the browser language, falling back to Ukrainian, then Russian, then English. Working
codename `sprout-log`, repo `example-org/sprout-log`; the codename stays out of user-facing text. Zorblat is an invented
product used as a test fixture; its demo domain is `zorblat.example.com`.

Mission: help people learn what each plant needs through short regular notes that build observation, not streaks for
their own sake. Values: noticing over schedules, calm focus, honest progress, respect for the owner's time, small and
steady.

## 2. The name

- **Spelling: Zorblat**, one word, written exactly like the demo host. Reason: the host fixes what users type; org,
  package and store names must be one string. "Zorb lat" is not used. Alternatives rejected: "Zorb Lat" (two forms to
  maintain), "ZorbLat" (looks like a programming language). This is the default, applied; the question is still open.
- **Tagline: "Water with intent."** (uk: Поливайте з умом., ru: Поливайте с умом.) Short, states the mission, works in
  all three languages. The Ukrainian and Russian lines are equal; neither is the translation of the other. Rejected:
  "Never guess again", "A calm way to green".
- **Wordmark:** the name is Latin and the same in every language, so there is no Ukrainian-first or Russian-first
  wordmark variant (closed).
- **Meaning:** an invented word with no meaning of its own. A plant lives by its own rhythm, not a fixed calendar.
- **The sound risk:** the word can read as playful or alien. Copy therefore stays plain and concrete, the store category
  is home and garden, and the one-word spelling keeps it apart. This is not a legal finding.
- **Availability: unknown.** `zorblat.example.com` is a reserved example host. Other domains, package registries, app
  stores, social handles and trademark were never verified (search with no hit is only weak evidence). Trademark is
  never claimed clear. Nothing in this overview says the name is clear.

## 3. The mark

Two marks exist. This page shows the new one.

- **New base, default shown here: Leaf.** A drop standing on a leaf, so the foot of the drop is the stem. The stacked
  lockup reads Zorb over lat. Three redrawn candidates: Stem (faithful clean-up), Bud (heavier, for small sizes), Leaf
  (Bud plus one orange spark above the drop; the spark is decoration and never sits on text). Leaf is only the default
  shown. The live pick is still open (`DEMO-logo-pick`).
- **Kit files today** are still the earlier mark: a rounded pot with an inward rim and one orange dot. They change when
  the pick is applied.
- Flat two-colour fills on a square grid; the mono mark uses `currentColor`. At 16 px the orange dot is one pixel, so the
  kit favicon would use Bud's drawing; this page's tab icon uses Leaf.
- Clear space and minimum sizes are not re-measured for the new mark yet. Do not stretch, outline, shadow, or write
  "ZorbLat".

## 4. Colour

| Role | Light | Dark | Rule |
| --- | --- | --- | --- |
| Paper | `#F7FAF7` | `#0F1A14` | page background |
| Ink | `#14281D` | `#EAF3EC` | body text |
| Primary (fern green) | `#1F6F43` | `#7FD6A2` | buttons, links, the mark |
| Orange (spark) | `#D9641E` | `#F59E5B` | decoration only, never text |
| Error | `#A8261E` | `#FF8A7A` | always paired with an icon or a word |

Green reads as calm growth, orange as the moment to act. Colour is never the only signal. The pairs are declared in
`brand.yaml`. Two alternative palettes, A (deeper pine) and B (plum), are on the Brand tab. The current palette stays
the default until the pick (`DEMO-palette-pick`).

## 5. Type

**Inter** for text: OFL-1.1, Latin and Cyrillic (`ї є і ґ ё ы э`), self-hosted, no third-party font request on a
user's page. **Manrope** is named for the wordmark and headings (semibold) but its files are not bundled yet; the lockup
text falls back to Inter. Outline the wordmark or add Manrope files before print or store use.

## 6. Voice

A patient, clear neighbour: warm, concrete, short sentences. Ukrainian and Russian address the owner formally ("ви",
"вы"); both follow their own plural and date rules.

| Do | Don't |
| --- | --- |
| "Still damp. Wait two days, then check again." | shame, guilt, streak pressure |
| "Your notes are safe." on an error | exclamation chains, hype, slang in system messages |
| explain a term in one line | botanical Latin without a plain name |
| Ukrainian and Russian plural and date rules | copied English formats, machine-translation smell |

## 7. Decisions log

| Date | Decision | Rejected | Reason | Source |
| --- | --- | --- | --- | --- |
| 2026-11-24 | Name is Zorblat, codename `sprout-log` retired from user text | keep the codename | not the product name | demo brief |
| 2026-11-24 | Demo host `zorblat.example.com` | a real domain | the fixture must stay fictional | demo brief |
| 2026-11-24 | Interface and book languages: en, uk, ru | uk and en only | three languages exercise the page | demo brief |
| 2026-11-24 | Spelling Zorblat | Zorb Lat, ZorbLat | matches host and handles | section 2 |
| 2026-11-24 | Tagline "Water with intent." | two other options | short, states the mission | section 2 |
| 2026-11-24 | Audience is beginners first | collectors only | widest need | section 1 |
| 2026-11-24 | One Latin wordmark for every language | a Ukrainian-first variant | the name is Latin | section 2 |
| 2026-11-24 | The drop-on-leaf drawing is the base of the new mark; Leaf is the default shown | pot candidates A, B, C as the base | reads at small sizes | `DEMO-logo-pick` |
| 2026-11-24 | Orange is decoration only | orange text | low contrast on paper | section 4 |
| 2026-11-24 | Dark error `#FF8A7A` | a paler red | colour-vision check | section 4 |
| 2026-11-24 | Dark variants are generated by the kit | `prefers-color-scheme` in the SVG | optimisers strip it | section 3 |
| 2026-11-24 | Inter text, Manrope wordmark | Onest | default; render test pending | section 5 |
| 2026-11-24 | Availability stays `unknown` | claim "clear" | only weak evidence | section 2 |

## 8. Open questions

Every row has a default that applies if nobody answers, and the date it takes effect. A row without a date has none
set: it stays open and its default keeps being used.

| Question | Status | Default if no answer | Takes effect |
| --- | --- | --- | --- |
| Confirm spelling Zorblat and tagline "Water with intent." | open, no answer recorded | the applied spelling and tagline | **2026-12-01**; asked 2026-11-24 |
| Logo pick among Stem, Bud and Leaf, and whether the orange spark stays | open, `DEMO-logo-pick` | Leaf, with the stacked lockup shown | no date set |
| Palette pick: current, A (deeper pine) or B (plum) | open, `DEMO-palette-pick` | the current palette | no date set |
| Which language a first-time visitor sees | open, new | the browser language, falling back to uk, then ru, then en | no date set |
| Native review of the Russian and Ukrainian product copy, tagline included | open | none recorded | no date set |
| Who holds `zorblat.example.com` DNS and which subdomains may be created | open, no answer recorded | none recorded | no date set; asked 2026-11-24 |
| Claim the package scope as a placeholder | open, no answer recorded | none recorded | no date set; asked 2026-11-24 |
| Who runs the trademark search | open, no answer recorded | none recorded | no date set; asked 2026-11-24 |
| Manrope files or an outlined wordmark, before print or store use | open | the lockup text falls back to Inter | before print or store use |

- Not yet built: PNG and ICO sizes, dark preview, hero and social images, the subdomain scheme file (app, api, docs,
  status under `zorblat.example.com`), and a brand book that shows the new logo and real Russian text.

## 9. Where everything is

All paths under `docs/design/` in the example repo.

| What | File |
| --- | --- |
| Brand package (research) | `brand/zorblat/brand-package.md` |
| Kit text, English and Ukrainian | `tool-brands/zorblat/BRAND.md` |
| Source of truth: colours, fonts, texts, assets | `tool-brands/zorblat/brand.yaml`, `brand.config.json` |
| Mark, lockup, mono mark, favicon (current files) | `tool-brands/zorblat/logo-mark.svg`, `logo-full.svg`, `logo-mark-mono.svg`, `favicon.svg` |
| New mark candidates and the Leaf lockups, badge, animation | `tool-brands/zorblat/variants/leaf/` |
| Brand book (built page) | `tool-brands/zorblat/brand-book.html` |
| This overview | `tool-brands/zorblat/OVERVIEW.md`, `overview.html` |
