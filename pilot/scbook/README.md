<!-- provenance: results of the SolidCraft book translation pilot (CamCraftLabs#768); our own text. The translated pages are derived from the SolidCraft book (MIT OR Apache-2.0); see the licence files in this folder. -->
# Pilot: four pages of the SolidCraft book in zh-CN, de and fr

**Unofficial machine-translated PILOT, for evaluation only.** No native speaker has read it. It is not endorsed by
SolidCraft, it is not published, and nothing of it goes to SolidCraft. The English book at <https://docs.solidcraft.io/>
is authoritative. Each page starts with a work-in-progress banner in its language and English, then this notice, both
with a link to its English page; each segment is `reviewed: no`. Each page ends with two "Suggest a change" links, which
open an issue form in Labs. [index.md](index.md) lists the pages.

- Source: the SolidCraft book (`docs/book/src` of tangency-labs/solidcraft), read with git only: now at `6bd4f8ebfa`
  ([second run](#second-run-2026-12-30)). The numbers above that section are of the first run, at `f04d12018c`.
- Translator of the first run: Claude Sonnet 5.5, one agent per language, through the job files of [tools/docs-i18n](../../tools/docs-i18n/README.md) with `--project solidcraft`. Same languages and set-up as the CamCraft pilot ([pilot/docs-i18n](../docs-i18n/README.md)).
- Glossary: `data/glossary`: the SolidCraft rows (`*-solidcraft.tsv`) and the shop glossary (termbase, books, native review); CamCraft's catalogue rows are left out.
- [zh-CN/](zh-CN), [de/](de), [fr/](fr): the pages. [memory/](memory): the segments. [check.json](check.json): the check. [usage.json](usage.json): tokens and time.
- Relative links and pictures point to SolidCraft's files, so they do not open here.

## Licence

The pages are translations of the SolidCraft book, Copyright (c) 2026 SolidCraft contributors, under the MIT License
or the Apache License 2.0 at your option: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE),
[NOTICE](NOTICE), copied unchanged from the same commit. The SolidCraft name is used only to name the source, as
[LICENSE-BRAND](LICENSE-BRAND) 2c allows; no logo, icon or other Brand Material is copied, and the notice says the
pilot is unofficial and not endorsed.

## Pages

| Page | Words | Segments |
|---|---:|---:|
| `introduction.md` | 314 | 13 |
| `guide/getting-started.md` | 4,901 | 100 |
| `guide/design-approach.md` | 1,220 | 72 |
| `guide/parameters.md` | 3,243 | 46 |
| **Total** | **9,678** | **231** |

The first pages of the user guide, chosen to come close to 10,000 words. `guide/ui-tour.md` (8,202 words) would have
made 17,880. Words are `wc -w` of the whole files, code included, as for the CamCraft pilot. These pages have no
`{{#include}}`.

## Check

| | zh-CN | de | fr |
|---|---:|---:|---:|
| Changed code block, inline code, link, number or structure | 0 | 0 | 0 |
| App labels not shown as the app shows them | 0 | 0 | 0 |
| Segments left in English | 0 | 0 | 0 |
| Glossary terms to check | 337 | 345 | 274 |
| with a glossary word | 249 | 267 | 230 |
| declared another sense | 88 | 78 | 43 |
| **violations** | **0** | **0** | **1** |

The one violation: fr `groove` in "lip and groove" of a plastic enclosure (`guide/design-approach.md`). The
glossary enforces *gorge* (books, a turned groove); the translator kept *rainure*, which is also the word of
SolidCraft's French app, but that row is an "app UI string" and only a hint.

Before the table was final: each translator ran the check itself (zh-CN: 3 refusals and 2 glossary lines at first;
de: 2 refusals, 54 glossary lines; fr: 0 refusals, 2 glossary lines). The page check then found one fault of the
tool: an address in inline code followed by Chinese text with no space was read as a longer address. It is fixed
with a test.

**Corrected by hand** (by Claude Opus 5.5; the records still name the translator model):

- "Designs, settings and setups from builds released under the previous product name" had a workpiece clamping for
  "setups": zh-CN *装夹*, now *安装配置*; de *Aufspannungen*, now *eingerichtete Installationen*. Both declare `setup`
  another sense. The glossary check cannot find this fault: it counts the clamping word as the right one.
- Five app labels stayed English in de and zh-CN, because the tool did not read SolidCraft's pending catalogue
  files: "New Parameter Group", "Use group name in expressions" and three mouse presets (Tinkercad, OpenSCAD, Alias).
  They are now as the app shows them. The French app shows these five in English, and so do the French pages.

## Cost and time

| | zh-CN | de | fr | mean |
|---|---:|---:|---:|---:|
| Output tokens | 56,313 | 70,455 | 74,368 | 67,045 |
| Output tokens per 10k words | 58,187 | 72,799 | 76,842 | 69,276 |
| List price, USD | 0.95-1.24 | 1.16-1.45 | 1.20-1.54 | 1.10-1.41 |
| **List price per 10k words, USD** | 0.98-1.28 | 1.20-1.49 | 1.24-1.59 | **1.14-1.45** |
| Time, minutes | 5.6 | 6.9 | 6.7 | 6.4 |
| **Time per 10k words, minutes** | 5.8 | 7.1 | 6.9 | **6.6** |

- Tokens are summed from each translator's own record of its model calls. Rates as in the CamCraft pilot
  ([usage.json](../docs-i18n/usage.json)); the five-minute cache write has no recorded rate, hence the range.
- Time is each translator's run, with its own checks and corrections. Not included: adapting the tool, the
  coordinator's review and build. The three languages ran at the same time.
- It is a list price. A run on a subscription uses its quota instead.

**Whole book** (234,945 words, 24.3 x this pilot): USD 27-34 and about 2.6 translator hours per language. For N
languages: USD 27-34 x N; 3 languages USD 80-102, 30 languages USD 803-1,022. An earlier version of this page said
126,601 words: that counted the files of the book, but 11 of the 41 are, in whole or in part, an `{{#include}}` of a file
outside it, which holds nearly half of the text that a reader sees (counted by `status` of the tool, at the same
commit). The generated command reference is in neither number. Native review is not included. The
developer guide and the reference have more code per word than these pages, so this estimate is high rather than
low for them, but they also have more terms that the glossary lacks.

## What remains

A native reader for each language. Publishing a preview needs the owner.

## Quality notes (read by models, not by a native speaker)

- **The glossary is a shop glossary; the book is CAD.** Many hits are another sense: a browser *tab*, a data
  *table*, a title *bar*, *fit* as a verb, *insert* a name, a software *setup* or *feed*, a boolean *tool* body.
  The translators declared 43 to 88 such senses per language; only samples were read. A CAD reader needs a sense
  note on these rows, or CAD rows of their own.
- **Missing terms**, the same in all three languages: timeline, rollback marker, driven and driving dimension,
  occurrence, variant/configuration, parameter sweep, snap fit, joint (in the CAD sense: zh-CN has only welded and
  pipe joints).
- de *Abhängigkeit* for `constraint` is SolidCraft's own catalogue word; the translator would prefer
  *Zwangsbedingung*. Kept, because the page should say what the app says.
- **App labels.** Bold labels that SolidCraft's catalogue has are shown as the app shows them in each language
  (for example de **Installieren**, **Trotzdem öffnen**). Not caught: a menu path with `›` (`**Help (?) ›
  Documentation**`; the tool splits paths at ` > ` and ` / ` only), and label names that are not bold ("Sketch
  Palette", the tab names). The translators handled these differently: de translated some and kept the capitals in
  English. A reader should compare them with the app.
- Text inside HTML blocks stays English: the alt text of the pictures and the video.
- "updates an install for all users for all users and an install just for you just for you"
  (`guide/getting-started.md`) reads like a slip but means that each install is updated in its own scope. de and
  zh-CN keep that sense; fr drops the second half (its previous sentence still says that the choice is kept). The
  de translator took it for a fault of the tool. Clearer English would help a translator; we report nothing to
  SolidCraft.

## Second run (2026-12-30)

The English pages changed between `f04d12018c` and `6bd4f8ebfa`. Three of the four pages have other text;
`guide/design-approach.md` is the same. Much of `guide/getting-started.md` moved to pages that are not in this pilot
(`install-reference.md`, `cli-reference.md`), so the four pages now have 6,020 words. The licence files are the same at
both commits.

1. 17 segments (913 English words) in each language were new or changed: 11 in `guide/getting-started.md`, 6 in
   `guide/parameters.md`. From `introduction.md` one paragraph is gone. Every other paragraph is as it was.
2. Draft by Claude Opus 5.6, with the old translation of each paragraph where the tool found one.
3. Second read of the 51 paragraphs beside the English, by the same model: meaning, numbers, units, commands, words left
   in English, glossary. It was not a fresh reader, and it is not a native review: each segment is `reviewed: no`.

Corrected, 7 places:

- de: "Its parts keep their size" began with *Ihre Bauteile*, which reads as "your parts"; now *Die Bauteile darin*.
- de: "If it doesn't start, see ..." was no complete sentence; now *lesen Sie die ...*.
- fr: the heading "Building it yourself" had no object; now *Compiler SolidCraft vous-même*.
- de and zh-CN: **On hover**, the setting of the mouse wheel, had the label of a window option (zh-CN: "show on hover"). The
  tool now takes the id that the app reads there. The French app has no text for that id and borrows the other one.
- fr: "an extrude" is now *une fonction Extruder*, with the glossary word.
- zh-CN, de and fr: the key **Tab** would have been shown as the sheet metal command Tab (de *Lasche*). It was found before
  the draft and is counted once; the tool now has it in its list of keys.

| | zh-CN | de | fr |
|---|---:|---:|---:|
| Page errors | 0 | 0 | 0 |
| Segments left in English | 0 | 0 | 0 |
| Glossary terms to check | 248 | 258 | 242 |
| with a glossary word | 199 | 205 | 210 |
| declared another sense | 49 | 51 | 27 |
| **violations** | **0** | **2** | **5** |
| violations in the segments of this run | 0 | 0 | 0 |

The seven violations are in paragraphs of the first run whose English did not change; the glossary did. de `link` is the
`solidcraft://` link, twice. fr `through` (twice) and `rest` are ordinary words there, `finishing` is *finissage*, and
`groove` is the one of the first run. A reader decides; nothing was changed.

Open for a reader: SolidCraft's French app shows two labels of these paragraphs in English (**Focused only**, **Open STEP
and other files in the units of new designs**), and so does the French page. The path **Preferences › Design › Step values
with arrows and wheel** is English in all three. Tokens and time were not recorded.
