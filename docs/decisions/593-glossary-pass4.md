---
issue: 593
summary: "Glossary pass 4: makers' own translations (HEIDENHAIN TNC 640, SINUMERIK, Hypertherm) aligned by section with the English edition; high only when two independent sources agree; conflicts kept side by side"
---

## CamCraftLabs#593, CamCraftLabs#756 - Shop-term glossary, pass 4: makers' manuals in many languages

**Decided.** For each term and language whose best row was missing, `low` or `medium`, the term was looked
up in the same edition of a maker's manual in English and in the target language, at the same place:

- HEIDENHAIN TNC 640, NC software 34059x-18 (10/2023): machining cycles, Klartext and DIN/ISO programming,
  18 glossary languages (Czech Klartext is the 34059x-17 edition). The place is the section number of the
  contents, or the Q-parameter number: the parameter prompts are short labels with the same number in
  every language.
- SINUMERIK 840D sl/828D Programming Manual Fundamentals and Milling Operating Manual, 08/2018, by section
  number (13 and 7 glossary languages; the Portuguese edition is pt-BR, and the note says so).
- Hypertherm Powermax65/85/105 SYNC operator manual 810470, by the order of the contents entries, 23
  glossary languages.

Each row is one native term, the edition id (`vendor-sources.tsv`, with the first 8 hex digits of the
PDF's SHA-256) and the printed page. The note starts with the place (`§ 6.9`, `Q370`, `contents entry 64`,
or `body text` where no aligned place had the word and the reader took it from the body of the same
manual). No sentence or heading of a manual is copied, only the term.

**Confidence.** Two independent sources that agree give `high`, one gives `medium` (the rule of the
brief, and the same rule as the book files: "a book and a machine manual agree"). Independent means
another maker, a book, IATE or TERMIUM, or a reviewed catalog (`high`/`medium`). Two manuals of one
maker count once, and a book-file row that cites a HEIDENHAIN or SINUMERIK manual counts as that maker.
A word that fits only a nearby sense is `low`, and its note names the sense. A word that the page uses in
another sense gets no row (see *Other senses*). The Haas rows of the pass
before stay `low` and do not count as a source: that translation reads as machine-made
(`593-haas-ngc-align.md`). An IATE entry counts only when its domain code is 6821, 6816 or 6411, its
reliability is 3 or 4, and its term is the same word; 55 IATE matches proposed by readers failed this.

**Disagreement.** Where a maker's word differs from another maker's word or from a `high`/`medium` row,
both rows stay and the new row's note says `conflict: <other word> (<source>)`. We do not choose; the
translator does. A word that contains the other (*Drehzahl* and *Spindeldrehzahl*) is noted as
`variant:`, not as a conflict. There are 136 conflicts.

**Confirmations instead of edits.** The brief asked to upgrade existing `low`/`medium` rows that a vendor
source confirms. AGENTS.md ("No shared lists") does not let a PR change lines in files that other PRs
also edit, and the `<lang>-books.tsv` files are such files (the open cross-check PR CamCraftLabs#774 edits
them too). So the book rows are not edited: the confirming vendor row names the book row in
`agrees with ...`, and because it has two sources it is `high`. 122 book rows are confirmed this way,
and 337 cells whose best row was `low` now have a `medium` or `high` row. For the same reason the pass-4
rows are in new `<lang>-vendor-2.tsv` files, not in the Haas `pl-vendor.tsv` and `it-vendor.tsv`.

**Other senses.** `low` does not keep a wrong word from a translator: `lookup` and `export --best` offer it
when no better row exists. So 278 readings are not rows but a record, `rejected-senses-vendor-2.tsv`
(word, edition, page, the sense the page gives), which no script exports:

- 193 rows whose own note denied the glossary sense ("not boring", "other than the machine").
- 67 rows without such a denial that read the same place, or a place with the same use, in that other
  sense: the gear tip diameter for *outside diameter*, back counterboring for *boring*, the ground clamp for
  *clamp*, plasma cutting for *cutting*, depth for *floor*, a batch list for *job*, the format name DIN/ISO
  for the organisation *ISO*. Six of these were `medium` or `high` (*ISO* in ko no sv zh-CN, and tr *lead
  angle* and *corner radius*).

- 18 rows in the UI or data sense of *control* (knobs on a panel), *table* (a data table) and *condition* (a
  jump condition): the README says that the native term is for the shop sense only. The ko *control* row
  that stays is now `medium`, because its second source was one of these.

This was decided from the notes of the rows; the pages were not read again. *Lead* and *face* have two shop
senses in `terms.tsv`, so a row for either stays. The record is about the
page, not a ban on the word as in `rejected-senses.tsv`: a correct word can stand at a place with another
sense. For example, cs *cutting* is recorded at the plasma page and offered from the thread-cutting
section. Tests hold that no pass-4 row denies its sense and that no recorded reading is offered.

**How it was read.** A script listed the aligned places per term and language. A reader chose the word
for the glossary sense, or none, for each one. A second script checked that the word is on the cited
printed page, with pages taken from the page footers. That check corrected 18 pages and left out 10 words
it could not find. A review pass then dropped 4 words whose sense was wrong. It lowered 22 words, and every Hypertherm row for *cutting*, to `low` with the sense named: verbs for *entry* and *exit*, a rounding word for *smoothing*, the English *inch* kept by
the maker, and plasma cutting for *cutting*, which means cutting with a tool edge (these *cutting* rows are
now in the record of other senses). Words already in
`rejected-senses.tsv` are not offered (4 left out).

**Why.** The same edition in two languages fixes the sense: the word sits at the same section or Q
parameter as the English term, so a pairing is not a guess. These makers have their manuals translated
for their own markets, unlike the machine-made Haas text. One of them is therefore worth one book
(`medium`), and agreement with a second source is worth `high`.

**Dropped.**
- Latvian, Slovak, Slovene and Traditional Chinese editions: not glossary target languages (Latvian has
  only SolidCraft UI rows). The Latvian rows were read but not added.
- TRUMPF, Bystronic, Meusburger, HASCO, Sandvik, Seco, ISCAR and Walter documents. They are not aligned
  section by section in the languages needed: the TRUMPF country brochures differ, some are in English
  and German only, and some are part-name catalogs. They are left for a later pass. The usinages lexique
  (fr, low confidence) was not needed: French had stronger sources for every term read.
- Domain names in the IATE export: they are mis-decoded (code 6821 reads "brick", 4816 "Barbados").
  Only the codes were used.
- Editing the book files (see above).

**Cost to change.** The pass-4 rows can be dropped as a block (`*-vendor-2.tsv`, its record included, `vendor-sources.tsv`, the
`vendor-2` kind in `termbase.LANG_FILE`). A native review replaces their confidence. If the owner wants the
book rows themselves upgraded, a later PR can apply the 122 named confirmations once CamCraftLabs#774
has landed.
