---
issue: 1106
summary: "Russian completes both Machinability catalogs with one/few/many forms after the public CLDR rules: derived x.few and x.many ids, a counted-pairs table per crate, and the translation tool that jobs and takes them"
---

<!-- provenance: decision record for the Russian catalogs and the count forms (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Russian, with one, few and many forms

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md). This file records what the Russian PR adds.

**Decided.**

- *Russian first among the rest*, glossary-first: `data/glossary/ru*.tsv` has 832 terms, the most of any language
  SolidCraft has that lacks a catalog. The order after it (ko; cs and pl, which reuse the forms below; it; ar; hu;
  pt-BR and pt-PT; tr; nb; fi; uk; da; bg; then the small-glossary languages) is in the claim on CamCraftLabs#1106.
  zh-TW waits for the traditional-Chinese mapping in `findings::catalog` to change first.
- *One, few and many after the public CLDR rules.* `findings::plural` gains `Form`, `form`, `has_forms` and
  `form_base`: a count in Russian takes one when `n % 10` is 1 and `n % 100` is not 11, few when `n % 10` is 2 to 4
  and `n % 100` is not 12 to 14, and many for the rest of the whole numbers; the other languages keep one and other.
  Provenance: our own code, after unicode.org's CLDR plural rules for `ru`.
- *Derived ids.* A forms language holds `x.few` and `x.many` beside the English pair `x.one`/`x.other`; the English
  has no such id. The check requires both forms of every counted pair and refuses any other id of its own, so
  `tests/translations.rs` still says "every id a language has is an English id". Each crate keeps the `COUNTED`
  table of its pairs and a unit test that every counted pair is in it; `one_or` and `tn` take the id from
  `plural::pick`: the form when the catalog holds it (21 takes `x.one`: `21 грань`), else one and other, so a partial
  translation stays readable. A text that shows a list and not its length (`грани 1, 2, ...`) takes one for one thing
  and other for more, whatever the form of the number.
- *The tool.* `catalog_jobs.py` knows the forms languages (`FORM_LANGS`): a job list adds the derived ids of every
  pair, an answer is checked against the pair's other text, `take` writes the derived ids into the locale files,
  and `check` fails on a forms language that lacks one.
- *Russian style.* Units stay Latin (mm, µm, rpm, mm²) and the decimal point stays "." (CamCraftLabs#768); `deg`
  becomes "°"; «…» quotes a term or a value and straight quotes what the user types; the register is formal, the
  imperative plural. "machining intent" is «намерение обработки»; a taper tap (long lead) is черновой
  метчик, a plug tap средний метчик and a bottoming one чистовой метчик; "SolidCraft headless" stays as the other
  languages keep it. `words/ru.json` names the word for each glossary thing, so the jobs agree with each other. A finding is замечание, a feature элемент, a design проект
  and a cutter фреза in both crates. A filled value stands in the nominative, so a sentence puts it after a colon, in
  brackets or in «…» and not after a preposition. `tests/text_ru.rs` of each crate holds these.
- *The page offers Русский*, and `the_page_offers_every_language` holds the list against the catalogs.

**Why.** Russian is the language with the most shop terms to honour, and the first Slavic language with four count
forms, so it exercises the whole mechanism at once: the derived ids, the counted table, the tool and the checks.
The CLDR rules are public and stable; the code follows them in our own words.

**Dropped.**
- *Generating the forms from one text at run time*: the checks could not see a wrong form, and the Russian forms
  are not suffixes of one text (`отверстие / отверстия / отверстий`); each form is its own translation.
- *New count ids (`x.1`, `x.2`, `x.5`)*: they would break "no id that English does not have" and the English
  fallback; the derived `x.few`/`x.many` keep both.
- *Cyrillic units* (мм, мкм): the numbers must stay comparable with the English texts and the machine manuals,
  as the docs decision keeps.
- *Machine translation of the 1,503 texts*: the tool calls no model; the answers here were read and written by
  an agent beside the English, and a native review comes after (the catalogs say so).

**Cost to change.** A language that needs the forms adds its tag to `plural::has_forms` and `FORM_LANGS`, and its
catalog holds the derived ids; the checks and the tool follow with no new code. A change of the Russian rules is
one arm of `plural::form` and its unit test. A counted text added to English needs a row in both `COUNTED` tables
and texts in every forms language, or the tests fail.
