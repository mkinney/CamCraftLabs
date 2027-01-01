---
issue: 1676
summary: "the words of a tool page: the English text is the key of its translation, one JSON file for a language, loaded when it is chosen and put in as text"
---

## CamCraftLabs#1676 - The words of the tool pages in each language

**Decided.** The source of a page text is the English in `index.html` or in the script that shows it, and that text is the key of its translations (`crates/<page>/locales/<file>/<language>.json`). A text that a plugin's catalog has already is named in `from-plugin.json` and taken from there. `build.sh` joins them to `page-<language>.json`. The page loads the one file of the chosen language, from its own folder, and nothing for English. A translation goes in as text: a link inside a sentence is `<1>...</1>` in the catalog, and the script puts the page's own element there. The content policy of the pages is as it was. A text without a translation is shown in English, and `page_texts.py check` fails in CI and names it. The format and its rules are in `scripts/page-text/README.md`.

**Why.** With the English as the key there is no second list of ids to keep, and a changed sentence cannot keep an old translation: on the privacy of a file or the limits of a check, that would say something that is no longer true. A catalog that cannot bring markup cannot bring a script or an address.

**Dropped.** Ids for each text: a changed English text would keep its old translations without a sign. Markup in the catalogs: it needs a filter in front of the page. All languages in one file: an English visit would load 24 of them. A library for translations: the two pages need about 100 lines. Translated words inside the sketches: most are longer than the English and run over the lines, so the drawing gets numbers and the words stand under it.

**Cost to change.** Low for the files: `page_texts.py` reads and writes them in one place. A changed English text needs its translation in each language in the same pull request.
