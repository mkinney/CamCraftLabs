<!-- provenance: user guide of the docs translation pipeline (CamCraftLabs#768); our own text. -->
# docs-i18n: translate CamCraft's (and SolidCraft's) Markdown docs

Splits English Markdown pages into segments, keeps a translation memory, checks each translation against the English
text and the shop-term glossary (`data/glossary`), and writes the translated pages. Python 3 standard library and git.

It reads CamCraft from a commit with git only and writes nothing there. It calls no model: it writes job files, and a
person, an agent or a batch API answers them. So it needs no key, and the translator can change without a code change.

## Run

```sh
tool="python3 -I tools/docs-i18n/docs_i18n.py"
src="--repo ../Camcraft --ref origin/main --path docs/user-guide --lang de --memory memory"

$tool status $src                                   # what is left to translate
$tool plan   $src --jobs jobs/1                     # writes jobs/1/de/01.json, 02.json, ...
#   answer each job: jobs/1/de/01.answer.json = [{"id": "...", "text": "...", "other_sense": ["face"]}]
$tool apply  $src --jobs jobs/1 --model NAME --dry-run   # checks the answers
$tool apply  $src --jobs jobs/1 --model NAME             # checks and stores them
$tool build  $src --out pages                       # writes pages/de/...
$tool check  $src --out pages --report report.json  # compares the pages with the English pages
```

Each job holds the rules of [rules.md](rules.md) and, for a language that has the file, those of `rules.d/<lang>.md`: its
word decisions. The first line of the file says who made them: a native reader (only Dutch, [rules.d/nl.md](rules.d/nl.md))
or the meaning reads of `pilot/docs-full/<lang>/REPORT.md`, which a model did. A native reader's answer replaces such a rule.
Portuguese has two files, and the tool names both variants `pt`: `plan --lang pt --rules pt-BR` (or `pt-PT`).
Norwegian is `no` in the tool and `nb` in its pages and rules: `plan --lang no --rules nb`.

**After a run**, before its pull request:

1. Put each new word decision into `rules.d/<lang>.md`, so the next run gets it: one line, which starts with the language.
2. Add the run to `pilot/docs-full/<lang>/REPORT.md` as its own section, "Second run (date)", below what is there. Never
   write a new report over the old one: the reasons of the earlier reads are only there.

`scripts/site/test_docs_reports.py` fails when a report loses a run or a read, or when a language has no rules.

When the English pages change, run the same commands again with a new jobs folder (`--jobs jobs/2`): only segments whose
text changed are in the new jobs. Such a segment has `before`: the old English text, its translation and whether that
was reviewed. It is the most similar text that the memory has for these pages and that no page has now; a short or
much changed text has none. `plan` refuses a folder that has jobs of the language, so it overwrites no answer.
`apply` stores the good answers in the memory and leaves the job files where they are; keep or delete them. When it
refused some answers, `plan` into a new folder too: it has only the segments that are still open.

`apply` and `check` end with 1 when something is refused or wrong. A glossary violation is a report line, not a
failure, unless `check` has `--strict-glossary`.

## After a CamCraft release: refresh the pages

A translated page whose English page has changed says so on the Labs site, and `/docs/` has the numbers of each language
(CamCraftLabs#1491). [behind.py](behind.py) counts them, by text: line breaks, comments and settings of a page do not count.

```sh
python3 -I tools/docs-i18n/behind.py count --out target/docs-behind.json    # git and GitHub, under a minute
python3 -I tools/docs-i18n/behind.py report target/docs-behind.json         # pages behind, for each language
```

It compares with what readers see: the last release `vN.N.0` for CamCraft's website (`site/content`), `main` for its user
guide (`docs/user-guide`) and for the SolidCraft book. "Behind `main`" in the report is what the next release will bring.
"Safety warning": a sentence that warns of harm (`DANGER`, `HARM` and `TOLD` in the script) is new, gone or has other words. These
pages first.

First name the release: a file `releases.d/vN.N.0.txt` with the 40-digit commit of its tag. The Labs site then says "translated
from CamCraft vN.N.0" on the pages of that commit; without the file it shows the commit alone.

Then for each language, one language in one pull request:

1. Bring the checkouts up to date: `git -C ../Camcraft fetch --tags origin`. Take the release tag as `--ref` for
   `site/content` and `origin/main` for `docs/user-guide`. Never take a ref that is older than the commit in
   `pilot/docs-full/<lang>/<part>-check.json`: the pages would go back.
2. Run `status`, `plan`, `apply`, `build` and `check` as in [Run](#run), once for each of the two folders, with `--memory
   pilot/docs-full/memory`, a new `--jobs` folder, `--out pilot/docs-full/<lang>/<part>` and `--report
   pilot/docs-full/<lang>/<part>-check.json`. `plan` writes jobs only for the paragraphs whose text changed.
   `build` writes every page again, so the footer of each page names the new commit, also of a page with no new paragraph.
   For `pt-BR`, `pt-PT` and `nb` the tool has another name (`pt`, `no`): copy the folder of the memory to that name in a
   folder outside the repository, give its parent as `--memory`, and copy the files back at the end.
3. A page that the English docs no longer have: delete its translation. A new page is in the jobs by itself.
4. Do the two steps of "After a run" above, and run `scripts/site` and `tools/docs-i18n` tests.

The SolidCraft book is the same with `--project solidcraft --ref origin/main --path docs/book/src` and
`pilot/scbook`: the pilot (CamCraftLabs#768) took four pages with four `--page` options, and the whole book
(CamCraftLabs#1585) takes none, one language in one pull request, from the one commit of SolidCraft's main that
the run names (docs/decisions/1585-solidcraft-book-full-run.md). Each language gets the passes of the CamCraft
guide run (`pilot/docs-full/<lang>/REPORT.md`), and a page whose English text holds a safety warning gets one
more full reading. The page SolidCraft generates, `reference/commands.md`, is left out of the translated book:
the project's `generated` list names it, the menu check skips it, and `check` fails when the book has it as a
source page any more.

After the last language, make the last known count again, in its own pull request:

```sh
python3 -I tools/docs-i18n/behind.py count --out tools/docs-i18n/behind.last.json
```

The site build makes its own count and takes this file only when GitHub does not answer; the site then shows the date of the
file. The site is built when something of it changes on `main`, not when CamCraft makes a release: until the first such change
after a release, or a run of the workflow `labs-site` by hand, the numbers online are those of the build before. The nightly run
(`docs-behind` in nightly.yml) has today's numbers in its summary, and it fails only when they cannot be counted.

The two sentences of the notice are in `pilot/docs-full/memory/<lang>/behind.jsonl`, machine translated and `reviewed: no`
like the rest. A new language needs them too; `scripts/site/test_docs_behind.py` asks for them.

## Compare two local pages

```sh
python3 -I tools/docs-i18n/docs_i18n.py check-pair english.md german.md
```

If either local page has invalid UTF-8, the error names that file. See the
[local input recovery guide](../../docs/tools/docs-i18n-pair-encoding.md).

This read-only command uses the same `checks.page_errors` checks as the pipeline, without a git checkout,
translation memory or language option. Exit codes: 0 for no differences in the checked features, 1 for reported
page errors, 2 for unreadable files or unsupported syntax. It preserves line endings when reading the files.
It checks code, links, numbers and known units, file names and page structure as described below. It does not
check glossary use, cross-page links, translation meaning or approval; use the pipeline and a native reader for those.

If committed source text is not valid UTF-8, the error names the Git operation and object.
See [source encoding recovery](../../docs/tools/docs-i18n-source-encoding.md) before retrying.

## What a translator cannot change

| Part | How |
|---|---|
| code blocks (fenced or indented), HTML blocks, comments, template lines, link definitions, front matter keys | never in a segment; compared on the built page |
| inline code, link targets, issue numbers, HTML tags, template calls | a token such as `⟦1⟧`; a lost or doubled token is refused, and so is a link target that does not directly follow its `[text]`. An answer that adds one of these, or only an end such as `<!--`, is refused too |
| backslashes, the `!` of an image, the nesting of HTML tags | compared: a `\` before a token would show code or a link as plain text |
| file names and paths (`settings.toml`, `docs/a.md`, `.step`, `~/x`) | a token, and compared. A name counts when its extension is in the list in `protect.py` |
| labels of the app (bold text that is a key of CamCraft's `assets/i18n/zh-CN.toml`) | a token; shown in the language of the app: translated where CamCraft has a catalogue, else English |
| numbers with sign, decimal point and unit (mm, µm, %, °C, rpm, mm/rev, m/min, min, bar, kN, kg and more: `UNIT` in `checks.py`) | compared; `0.245 mm` stays `0.245 mm` in each language, and `mm/rev` is not `mm/min`. Not compared: `in` and `s` alone, and each unit that is not in `UNIT` |
| names with a digit or `_` (`AGIE_QN2`) | compared |
| headings, lists, table shape | compared on the built page |

`check` reads the built page again and does not trust the memory. It also looks for links to a heading of the same
page that find no heading: translated headings keep the id of the English heading. Headings with the same text get the
ids that GitHub and Zola give them: `part`, `part-1`, `part-2`.

`check` also follows each link to another translated page in `--out`, also one of an earlier run, and fails when the page
does not have the anchor. In the `folder` layout a heading gets the English id only when a page of the same run links to
it, so build pages that link to each other in one run. A link to a page with no translation is counted, not an error.
In the `suffix` layout links still name the English file; the check looks at the translated page next to it.

A text that is in two kinds of place (a paragraph and a front matter title) has one record, and its translation must fit
both. When a page later has the text in a place where the stored translation cannot stand, the segment is open again. A
reviewed one is not: `check` reports its page.

The memory holds app labels in English, and `build` writes the label of that day. When CamCraft renames a label, `check`
fails on the old page and a new `build` repairs it, with no new translation.

A bold text that is the name of a heading of the page (`see **Select a die opening** below`) gets the translated
heading when the page is built, and `check` looks for it.
A heading that is also a name in the app, which CamCraft's catalogue does not have, goes into `APP_NAMES` of
[build.py](build.py): **Recipes** is a column of the tool list, so it stays English in bold.

The check cannot see a wrong meaning: a lost "not" passes. That needs a reader.

## Memory

`--memory` names the parent of the language folders. Existing non-directory
paths are refused; see [memory path recovery](../../docs/tools/docs-i18n-memory-paths.md).

`<memory>/<lang>/<page>.jsonl`, one JSON object per segment (duplicate field names are refused, including escaped spellings of the same name; diagnostics quote and escape the field name): `hash` (of the English text), `source`, `text`, `model`,
`date`, `reviewed` (`yes` or `no`), `other_sense`. A new translation is `no`. A person who has read a segment changes
it to `yes`; `apply` never replaces such a segment. A page with an unreviewed segment has a "machine translation"
notice. With `--target labs` a description in the front matter does not count for that: the preview does not show it.

Memory loading refuses malformed JSON and invalid field types with the filename and line number. Text fields must be
strings; `other_sense` must be a list of strings. Refused input is left unchanged.

## Feedback from a reader

For a feedback export that cannot be read, see [feedback input recovery](../../docs/tools/docs-i18n-feedback-input.md).

The "Suggest a change" footer of a preview opens an issue with the label `docs-feedback`. `feedback` takes it back into
the memory:

```sh
gh issue view 900 --json number,body > 900.json     # the tool itself uses no network
$tool feedback --repo ../Camcraft --ref COMMIT --path docs/user-guide --memory memory --issue 900.json
```

It finds the paragraph on the page (also when it was copied without its Markdown marks), prints the English text, the
text of now and the new text, and runs the checks of `apply`. Nothing is stored. The issue can be from anybody and can
hold a remark instead of a better text, which the checks do not see: **a person who knows the language reads the three
texts** and then runs the command again with `--accept`. The segment is then `reviewed: yes`, with `feedback
CamCraftLabs#900` after the old `model`. Build the pages again after that. `--ref` is the commit that the pages are
built from.

- `--text FILE` gives the whole new paragraph, as the page shows it and with its Markdown marks. It is needed when the
  suggestion is a remark or has lost its code marks or links.
- A reader may break a paragraph into lines (CamCraftLabs#1721). In the file of `--text` a line that ends with a backslash
  goes on in the next line of the page. It stays one segment with one flag, and each link, number and name must still be
  there. Only `feedback` takes such a text, and only for a paragraph that is not in a list, a quote or a table.
- Before a text is stored, the pages are built with it (`rendered.py`). Each page that has it must render to the same blocks
  (number, kinds, nesting), links and code pieces as with the English text in that place. Then the function of `check`
  (`build.check_built`) reads the built pages, and a fault that is not there with the English text refuses the new one. The
  command says why in one sentence and stores nothing. So an empty line, which starts a new paragraph, is refused, and so
  is a line break in the bold name of a section or a button.
- `--segment ID` names the paragraph when the text of the issue finds none or more than one; the command lists ids.
- `--other-sense TERM` as `other_sense` in an answer.
- An issue about the English text stores nothing: the command prints where the English page is.

### A page that a reader found good

[page_read.py](page_read.py) marks each segment of a page that a native speaker has read, in one step, and prints the segments that
changed since ([when and how](../../docs/docs-previews.md#a-page-that-a-native-speaker-has-read)). It changes no text.

### Report a wrong translation

On the Labs site each translated text has a flag (⚑), and the machine translation notice has the link "Report a wrong
translation" ([report.py](report.py)). They open the
[wrong translation form](../../.github/ISSUE_TEMPLATE/docs-wrong-translation.yml) with the page and the language filled
in; a flag also fills in the id of the segment. The reader adds the better wording. `feedback` takes such an issue in the
same way, and finds the paragraph by the id:

- `Page` in the issue says which `--path` to use. A page of `site/content` is in the full guide only: `--memory
  pilot/docs-full/memory`. A page of `docs/user-guide` is there and in the pilot (`pilot/docs-i18n/memory`): run it for the
  memory whose text is wrong, or for both.
- With no sentence in the issue, the proposal is the text of the whole segment; a much shorter one gets a `note`.
- A flag that was copied with the text is removed.
- When no segment of the page has the id (the English text changed after the report), it looks for the sentence; with no
  sentence it stops and says so.
- Before `--accept` it also prints the glossary words of each term in the segment.

**A term that is wrong in the glossary:** correct the row in `data/glossary` first. Then list the segments that use it:

```sh
$tool status $src --term stock      # the English term; repeat --term for more
```

Each segment has its id, its pages, its text and a state: `glossary word`, `no glossary word` (to correct now),
`another sense`, `only in a label`, `term not enforced` or `not translated`; `reviewed` when a person has read it.

The label of the link in a language is the file `report.d/<lang>.txt`; without the file it is English. The links are not
in the Markdown pages: the site finds the segment of each text in the memory, so pages that were built before get them
too. Two English texts with the same translation (Option, Options) get no flag, because the id would be a guess; the link at the
notice is for these. `/docs/review/` of the site shows, for each language, the pages, the reviewed segments and the open
reports.

Feedback exports whose JSON nesting exceeds the parser limit return status 2 and name the input file.
See [feedback nesting recovery](../../docs/tools/docs-feedback-nesting.md) for a fresh export and retry.

## What the build adds to a page

The texts are in [additions.py](additions.py) and [projects.py](projects.py). They are translated like a segment, and the
addresses in them are tokens. `--target` says where the pages go:

| | `labs` (default): a preview | `project`: the project's own repository |
|---|---|---|
| work-in-progress banner, in the page's language and English, with a link to the official page | first on each page and on `index.md` | none |
| machine translation notice, while a segment is unreviewed | yes | yes |
| "Suggest a change" footer: fix the translation, fix the English text | both open the [docs feedback form](../../.github/ISSUE_TEMPLATE/docs-feedback.yml) of Labs with page, language and source commit filled in | the GitHub editor on the translated file and on the English file |
| `index.md`, with a link to each page of each language | yes | no |

`build` ends with 1 when one of these texts has no translation. `check` fails a page whose banner is not first, or whose
notice or footer is missing or names another page or commit. Use the same `--target` for all commands of a run.

`project` expects the translated files below `--path`, in the form of `--layout`. The project decides where they go; if
it is elsewhere, change `links` in additions.py. SolidCraft's notice says that the pages are an unofficial pilot, so it
needs a new text before `--project solidcraft --target project` is used.

## Glossary check

A term is enforced when the glossary has a `high` or `medium` word for it (native review, book, termbase or a
catalogue of the two projects). One of these words, or an inflection, must be in the translation. The translator can
name a term in `other_sense` when the English word means something else there; the report counts these apart. The check
compares words, not senses, so read both lists.

An inflection counts when it starts as the glossary word does (all but the last two letters, at least four), or when it is
one of the regular forms of [inflect.py](inflect.py): `spanen` for `spaan`, `teruggetrokken` for `terugtrekken`, `осей` for
`ось`, `cebi` for `cep`. These forms are closed lists for nl, de, fr, it, pl, cs, ru, uk, tr and sv, and are compared with
whole words. Spanish and Portuguese need none. Romanian has the same fault (`axă`, `axe`) and has no list yet. A compound
that is not listed (Swedish `ytnormalen` for `yta`) is still reported.

## Projects and pages

`--project camcraft` (default) or `--project solidcraft` ([projects.py](projects.py)) sets these things:

| | camcraft | solidcraft |
|---|---|---|
| app labels | `assets/i18n/<lang>.toml` | `assets/locales/<lang>.json`, the files of `assets/locales/pending` and `crates/ui-text/locales/<lang>.json`, by message id through the English ones; when several ids have the same English text, the one that SolidCraft takes. Key names (**Enter**, **Shift**) are not labels |
| notice | under the first heading | before the first heading, with a link to the English page |
| official page | the file on GitHub | the page on docs.solidcraft.io |
| glossary rows | all | without CamCraft's catalogue rows (`*-camcraft.tsv`) |

`--page guide/a.md` (repeatable) takes only these pages below `--path`; a page that is not there is an error.

## A book (mdBook)

SolidCraft's docs are an mdBook. With `--project solidcraft` ([mdbook.py](mdbook.py)):

- **Includes.** `{{#include file}}` (also with `:5`, `:5:10`, `:5:`, `::10` or `:anchor`) is replaced by the text of the
  file at the same commit, also inside a code block. So the included text is translated, counted and checked, and a change
  in the file opens its segments again. A translated page has no include left. A file or an anchor that is not there is
  an error that names the page. Anchor starts and ends must be paired; an unmatched marker is an error too.
  The links of an included file stay as they are and start from the page, as in mdBook;
  `check` fails for one that finds no heading there, also when the English book has the same fault.
- **The menu.** In `SUMMARY.md` only the titles are translated. A title with the same words as a heading has the same
  record, so the two are equal. The menu gets no banner, notice or footer, because mdBook takes a link in it for a
  chapter; the pages have them. `check` compares the chapters, their order and their levels with the English menu, and
  fails and reports in `page_errors` the chapters that have no file in the language's folder: mdBook stops at one, or writes an empty page.
- `<out>/<lang>` is then the `src` folder of a book in that language. Copy the pictures and films (`media`) and the pages
  that SolidCraft generates (`reference/commands.md`) into it yourself, and give the book its own `book.toml`.
- `{{#title}}`, `{{#playground}}` and `{{#rustdoc_include}}` are an error; SolidCraft's book has none.

## Layouts

`folder` (default): `de/guide/a.md`, links and paths as in the issue. `suffix`: `guide/a.de.md`, with `{#id}` on each
heading, for the Zola site; not for a book. See the plan in the pilot folder before the first use on the site.

## Not supported

YAML front matter and underlined headings (an error names them); text inside HTML blocks (it stays English); a
comment without an end (an error).

Tests: `python3 -I -m unittest discover -s tools/docs-i18n/tests -p 'test_*.py'`

SolidCraft JSON catalogues must have unique keys in every object, including locale
objects in pending catalogues. Duplicate keys are refused instead of silently
selecting the last translation. Separate catalogue files keep their existing
precedence (main, pending, then shared). Pending catalogue filenames may contain
non-ASCII characters, quotes or newlines; they are read as complete Git paths.

If loading a translation memory reports `memory file is not valid UTF-8`, use the
[named-file recovery guide](../../docs/tools/docs-i18n-memory-encoding.md).
