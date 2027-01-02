# The languages of the tool pages

The Machinability and the Moldability page are written in English. The language list at the top changes the whole page, with no reload (CamCraftLabs#1676). English loads no catalog; another language loads one file, `page-<language>.json`.

## A new or changed text

Write it in English, once:

- in `index.html`: as it is. An element with words of its own is one text; an element inside it is `<1>...</1>` in the catalog.
- in a script: `t("Score {score} of 100", { score })`, `tn(n, "{n} place", "{n} places")` for a count, `mark("...")` where a table holds the text, and `rich("See the <1>notes</1>.", [link])` for a sentence with an element in it. Give `say()` and `live()` a function, so that a change of the language writes the text again.

The site build adds texts to both pages too (CamCraftLabs#1704): the top bar (`scripts/site/topbar.py`, `topbar.html`), the line at the top (`sitelib.LINES`), the picture (`heroes.py`, `strips.py`) and the build commit. `page_texts.py` reads them from the functions that write them. A label of the bar that is words and not a name has `words = true` in `tools.toml`. `scripts/site/page-language-test.mjs` looks at the built site.

Then add its translation in each language. The English text is the key, so a changed text needs new translations too.

```sh
python3 scripts/page-text/page_texts.py check        # names each text without an entry, and each entry without a text
python3 scripts/page-text/page_texts.py check de     # one language
python3 scripts/page-text/page_texts.py tidy         # the files in the order of the page, one line for an entry
```

CI runs the check. On the page, a text without an entry is shown in English.

| File in `crates/<page>/locales/` | Texts |
|---|---|
| `shared/<language>.json` (machinability-web) | those of both pages |
| `page/<language>.json` | `index.html` and the scripts |
| `presses/<language>.json` (moldability-web) | the table of the injection presses |
| `sketches/<language>.json` | the labels of the sketches |
| `from-plugin.json` (machinability-web) | `{English: id}`: texts that the plugins have already. They come from the plugins' catalogs, so the page and the plugin say the same |

A count is an object with the forms of the language: `{"one": "{n} Stelle", "other": "{n} Stellen"}`. Use the words of `data/glossary`. Keep each number, unit, `{name}` and `<1>` mark. Write no HTML: a catalog goes into the page as text.

## What stays English

`translate="no"` keeps an element as it is (a name, the title of a source). `data-code` is on an element that a script writes, `data-code="all"` also leaves its attributes. In a text with `data-t` each number is `{1}`, `{2}`, so one entry serves each press.

In a sketch there is no room for longer words. In another language each label becomes a number, and the words stand in a list under the sketch.

## Another tool page

1. Ship `bidi.js`, `i18n.js`, `language.js` and `page-text.js` of `crates/machinability-web/web` in its `build.sh`, and call `page_texts.py build <page> <folder>` there.
2. Put the list and the line under it into `index.html`, as on the two pages, and write `web/catalogs.js` with one line for each language.
3. In `app.js`, call `readPage()` first and `createLanguage()` when the page is ready for a choice.
4. Add the page to `PAGES` in `page_texts.py` and in `crates/machinability-web/web/smoke-language.mjs`.
