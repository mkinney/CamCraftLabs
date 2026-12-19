<!-- provenance: results of the SolidCraft book translation pilot (CamCraftLabs#768); our own text. The translated pages are derived from the SolidCraft book (MIT OR Apache-2.0); see the licence files in this folder. -->
# Pilot: four pages of the SolidCraft book in zh-CN, de and fr

**Unofficial machine-translated PILOT, for evaluation only.** No native speaker has read it. It is not endorsed by
SolidCraft, it is not published, and nothing of it goes to SolidCraft. The English book at <https://docs.solidcraft.io/>
is authoritative. Each page starts with this notice and a link to its English page; each segment is `reviewed: no`.

- Source: the SolidCraft book (`docs/book/src` of tangency-labs/solidcraft) at `f04d12018c`, read with git only.
- Translator: Claude Sonnet 5.5, one agent per language, through the job files of [tools/docs-i18n](../../tools/docs-i18n/README.md) with `--project solidcraft`. Same languages and set-up as the CamCraft pilot ([pilot/docs-i18n](../docs-i18n/README.md)).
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
made 17,880. Words are `wc -w` of the whole files, code included, as for the CamCraft pilot and for the whole book
(126,601 words).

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

**Whole book** (126,601 words, 13.1 x this pilot): USD 14-18 and about 1.4 translator hours per language. For N
languages: USD 14-18 x N; 3 languages USD 43-55, 30 languages USD 433-552. Native review is not included. The
developer guide and the reference have more code per word than these pages, so this estimate is high rather than
low for them, but they also have more terms that the glossary lacks.

## What remains

Two requirements of the owner (CamCraftLabs#768, 2026-12-19) are **not** in these pages. They are to be built once, in
the pipeline that is kept (#770 or #771), and both are needed before any preview is published:

- a **"Suggest a change" footer** on each page, with a link to fix the translation and one to fix the English text; for
  the pilot both go to an issue form in Labs
- a **work-in-progress banner in the page's language and in English** on each page and on the index, with a link to the
  official page, and a build that fails without it. The notice here is in the page's language only.

Then a native reader for each language. The branch of #770 has changed the segmenter since these pages were built, so
they are built and checked again when the two come together.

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
