# Translating the CamCraft docs

`scripts/docs-i18n/docs_i18n.py` turns CamCraft's English docs pages into translated pages (CamCraftLabs#768). It splits a page into segments, keeps each translation in a memory, checks it against the English and the [shop-term glossary](../data/glossary/README.md), and writes the page in the other language. Python 3, standard library only.

It calls no translation service. A person or a model fills in the text; the tool decides what needs a translation and whether the result may be used. Nothing goes to CamCraft until the owner and CamCraft's maintainer agree.

## Use

`../Camcraft` is a checkout of CamCraft. The pages are `docs/user-guide`, `docs/tester-kits` and `site/content`.

```sh
tool="python3 -I scripts/docs-i18n/docs_i18n.py"
$tool status --docs ../Camcraft --lang de                                   # what is left, per page
$tool export --docs ../Camcraft --lang de --page docs/user-guide --out todo.jsonl
# fill in "text" in each line of todo.jsonl
$tool import --docs ../Camcraft --lang de --model <model id> todo.jsonl     # checks, then adds to the memory
$tool render --docs ../Camcraft --lang de --out ../Camcraft                 # writes page.de.md next to page.md
$tool check  --docs ../Camcraft --lang de                                   # checks the whole memory again
```

When the English changes, only the changed segments come out of `export`. Such a line has the old English and its translation in `before`, where a near one exists. A new line wrap is not a change.

`render` writes a page only when all its segments are translated. `--partial` also writes pages with English left in them, and says how many segments that is.

## Filling in a segment

One line of the export:

| Field | Use |
|---|---|
| `source`, `kind`, `under` | the English, what it is (`paragraph`, `item`, `cell`, `heading`, `meta`), and the heading above it |
| `glossary` | the shop terms in it, with their meaning and the words to use |
| `text` | **write the translation here**, as one line of Markdown |
| `other_sense` | optional: `{"tab": "a tab of the window"}` for a glossary term that has another meaning in this sentence |

- Keep code, links, file names and numbers with their units exactly: `5 mm` stays `5 mm`, with a decimal point. An axis letter stays with its signed value: `X-5 mm`, not `-5 mm in X`.
- Keep each `+`, `-` or `±` in front of a number, also with spaces around it: `stock top + 10`. A hyphen with a space before a number (`Step - 5 mm`) counts as a sign, so it stays too, even where it is a dash.
- Keep bold button and page names in English until the app has the language. The app shows them so.
- A term that stays in another sense needs `other_sense` with the reason. The reason stays in the memory, for the reviewer.

`import` takes a file as a whole. If one segment fails, it names each problem and writes nothing.

## What is checked

| Check | Refused |
|---|---|
| Kept parts | a code span, link target, file name, option, number, sign or unit that is missing, changed or new; also the axis letter of a signed value (`X-5`, `X = -5`) |
| Form | a line break, a `\|` in a table cell, a start that reads as a list or heading, bold text that does not close |
| Shop terms | a term of the top 300 with none of its glossary words in the translation, also inflected or in a compound |
| Left in English | a sentence that is the same as the source |
| Whole page, at `render` | any change in the order of blocks, in a code block or in other text that is not a segment |

**Not checked:** whether the sentence is right. A lost "not" passes every check. Numbers written as words ("twice") are not compared, and neither is "in" after a number: it is too often the word "in". Swapped values pass too, because the word order may change: "X to 5 mm and Z to 10 mm" can come back as X 10 and Z 5, and so can two code spans or two links. Only a reader who knows the language and the trade finds these.

These forms around a sign are not compared either:

- an axis letter with a space and no sign: `X 5 mm` can become `Y 5 mm` (`X5` is compared);
- a sign in front of a word or a bracket, and `*` or `/`: `top + clearance`, `2 - (s / 2)`;
- a hyphen between a letter or digit and a number without a space: `5-10 mm` is a range and may become "5 to 10 mm". Written with spaces, or with the minus sign `−`, it is compared.

Some Markdown forms are refused, with the line number, because the tool cannot split them safely: block HTML in a quote or a list item, a quote or list that starts in the first line of a list item (`- > text`), a `<pre>`, `<script>`, `<style>` or `<textarea>` block with an empty line in it, an underlined heading over several lines, and a table whose header or second line has no clear `|`.

An HTML block (`<details>`, or a tag alone on its line) is not translated. `render` says how many of them have words, which stay in English. A line that goes on after an inline tag, such as `<kbd>Esc</kbd> closes the panel.`, is a normal paragraph.

## Review

Each segment is stored with `reviewed: false`. A reviewer gets the translations with `export --unreviewed`, corrects `text`, and `import --reviewed` stores them as reviewed. The `--model` of a line that a person wrote is `human`.

A written page says what it is. Site pages get `machine_translated = true` and `translation_reviewed` in `[extra]` of the front matter, for a notice in the template. Other pages get an HTML comment, which a reader does not see.

Each heading of those other pages also has `<a id="..."></a>` with the id that GitHub gives the English heading: before the text, or after it when the heading is underlined with `===` or `---`. A link from any page to `page.de.md#some-heading` then still finds it.

## What the site needs

CamCraft's site uses Zola. Zola takes a translation from `page.de.md` next to `page.md`, not from a `de/` folder, so the tool writes that form. It also does these, so that links keep working:

- each heading gets the id of the English heading, so a link to `page.md#some-heading` still finds it;
- a link to a page that is translated too goes to the translation, and any other link stays on the English page;
- `aliases` are left out, because two pages cannot have one address.

Still to do in CamCraft's `site/`, from reading its files at `e169be62`:

- `config.toml` has no `[languages.<tag>]` entry;
- `base.html` has a fixed `lang="en"`, the search index of the default language, and menu text in English;
- `base.html`, `index.html` and `guide-nav.html` name the English sections by path (`@/guide/_index.md`);
- nothing shows a language switch or the notice.

## Files

`data/docs-i18n/<lang>/<page>.jsonl` is the memory, one segment per line. The format is in [the decision](decisions/768-docs-translation-memory.md). The English and the translations are from CamCraft's docs (Apache-2.0).
