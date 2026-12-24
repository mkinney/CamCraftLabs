---
issue: 1106
summary: "Translated Machinability texts are JSON files, locales/<tag>/*.json, that the build makes into tables; a check compares numbers, units and codes, and each language gets an independent meaning read before it is offered, marked as not natively reviewed"
---

<!-- provenance: decision record for the translated catalogs of Machinability (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Machinability in more languages

**Decided.**

- *Format.* `crates/machinability/locales/<tag>/*.json` (findings, fixes, settings and the texts of the data files) and
  `crates/machinability-plugin/locales/<tag>/*.json` (the panel): one object from id to text, with the tags of the Make
  Parametric plugin. `build-support/locales.rs` makes them into the sorted tables of `findings::catalog` when the crate is
  compiled, so no file is parsed at run time and a new language adds files and no line to a list. The plugin's German texts
  moved from `src/text/de.rs` to this form.
- *Native review.* `_note` in each file says that no native speaker has reviewed it. `_reviewed` lists the ids that one has
  read; the translation tool (`scripts/plugin-text/catalog_jobs.py`) makes no job for them and never replaces them.
- *What a program checks.* Each language has every English id and no other. For each id the placeholders, the numbers with
  sign and unit, the codes (`M6`, `R0.5`, `MACH-...`) and the words in backticks are those of the English
  (`tests/translations.rs`). The decimal point stays, as decided for the docs (CamCraftLabs#768): `1,3 x` in the older
  German texts was wrong by this rule and is corrected. A text that names a button names it by its label.
- *What a reader checks.* A program cannot see a reversed warning. One agent that did not translate reads every text of a
  language beside the English for changed meaning only, and a second one reads the texts that warn or limit again.
- *The rating does not depend on the language.* `crates/machinability-web/tests/languages.rs` rates every test part in every
  language and compares the whole answer with the English one: findings, order, severity, score, marks and numbers.
- *Where it shows.* The web page has a list "Language of the result". English is the start, whatever the browser's language
  is, and a translation shows a note that no native speaker has checked it. The language is a value of the calling thread
  (`machinability::text::with_language`), so the plugin needs one call when SolidCraft tells plugins its language
  (tangency-labs/solidcraft#34120). Until then the plugin is English.

**Why.** A wrong limit or a lost "not" in a finding can scrap a part, and the maintainers do not read most of these
languages. The first meaning read found 10 changed meanings in the 1,503 German texts and 27 in the Dutch ones, all in
texts that had passed the program's checks. One was on `main`: the severity "unsafe" was "Unsicher" (uncertain).

**Dropped.**
- *JSON read at run time*, as Make Parametric does: this catalog is about twenty times as large (1,503 texts to 74), and SolidCraft gives the
  plugin's listener a fixed fuel (CamCraftLabs#384).
- *One file for each language*: over 1,200 lines, and two changes would meet in it.
- *The browser's language as the start*: a user would get an unreviewed translation without asking for one.
- *A stored hash of the English text*, as the docs memory has: an edit of an English text would then need every language
  in the same PR. The price is below.

**Cost to change.** A new English text needs a text in every language, or `tests/translations.rs` fails. A changed English
text whose numbers and codes stay the same keeps its old translation and no check says so: change the translations with it
(`catalog_jobs.py jobs --again`). A data text in a list has a new id when its English changes, so that one is found. Every
crate that uses `machinability` compiles all its languages in: the web module grows by about 0.14 MB for each language. A language that needs more than the forms for one and for other numbers has its rule in
`findings::plural` (French and Romanian have one). No new dependency: `serde_json` is now also a build dependency of the two crates.
