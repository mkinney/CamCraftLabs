---
issue: 1223
summary: "A guide whose language has fewer than 50 shop terms from a trusted source says so on each page; the site counts them from the glossary at each build, and a glossary change on main builds the site"
---

## CamCraftLabs#1223 - The note on guides whose shop terms have no source yet

**Decided.**
- The site build counts, for each language of `/docs/guide/`, the glossary terms that have a word from a book, a termbase,
  a maker's manual or a native reader. Below 50 (`FEW` in `scripts/site/docs_terms.py`), each page and the contents of the
  language have the note, in the language and in English. The start page gives the count of every language.
- Only rows that the glossary trusts count: `high`, `medium`, or a native reader's verdict that settles the term. A `low`
  row, a word of the CamCraft or SolidCraft catalog, a Wikidata label, an app UI string and an agent's word do not.
- A push to `main` that changes `data/glossary/` or `scripts/glossary/` now starts the site workflow. Else the note would
  stay online after the glossary has enough terms.

**Why.** The limit of 50 and the four kinds of source are those of the issue. `low` means a nearby sense, a doubtful scan or
a machine-made translation (`data/glossary/README.md`), so it does not back a shop word. On the day of this decision the
languages online are the same with and without the `low` rows.

**Dropped.**
- The note in the Markdown pages (`tools/docs-i18n`): it would change only when a language is built again, not by itself.
- A list of languages in the code: the issue asks for a rule. The rule also gives the note to Bulgarian, Hebrew and Hindi,
  which the issue does not name.

**Cost to change.** The limit is one number. A new origin or confidence value of the glossary needs a line in
`docs_terms.py`.
