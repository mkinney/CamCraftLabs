---
issue: 593
summary: "shop-term glossary in `data/glossary/`: 398 terms from both projects' English UI strings, ranked by count and literal-translation risk; first fill for the top 300 from IATE and TERMIUM Plus only, native term and entry id only, each entry read and accepted for the shop sense; one TSV per language; empty cells say `needs book source`; second source: the native terms that SolidCraft's ja/zh/ar/de/ko catalogs and CamCraft's zh-CN catalog use, one cited message per term, in separate files, disagreeing sources both kept; exact-match SolidCraft UI strings for 31 catalogs (MIT OR Apache-2.0) as `app UI string` rows below book rows; a native Romanian review in `ro-review.tsv` and a `keep-english` status"
---

<!-- provenance: decision record for the shop-term glossary (CamCraftLabs#593); our own text. -->
## CamCraftLabs#593 - Shop-term glossary: terms from both projects, first termbase pass

**Decided.** A machine-readable glossary in `data/glossary/`: `terms.tsv` (the top 300 of 398 shop
and CAD terms found in the English UI strings of CamCraft and SolidCraft, with risk, our own
one-line meaning, string counts and one example string), `terms-more.tsv` (ranks 301 to 398), and
one file per target language (23 files: term, meaning, language, native term, source, confidence,
note). Every term-language pair has a row; an empty native term is marked `needs book source`
with the reason. The first fill uses two public termbases only, IATE and TERMIUM Plus, and records
the native term and the entry id, nothing else. Each accepted entry was read by us and judged to be
the shop sense (`reviewed-entries.tsv`); entries in another sense are not used. Confidence:
`high` = machining or mechanical subject and a reliability mark, `medium` = other technical subject
or a lower IATE reliability, `low` = no reliability mark or an uncertain match. The files sit under
`data/` beside the other data sets rather than under `docs/`, and they are split per language so
that no file passes 400 lines (the largest has 302).

**Why.** The issue asks for the terms that general translators and models get wrong, with a cited
source for each native term. Ranking by `risk² × ln(2 + count)` puts the words with an everyday
meaning (tool, face, setup, stock, body, post, sheet, pass, fixture, offset, finish, link, fit,
tab, drawing, feed, chain, insert, joint, round) above transparent ones (G-code, lathe, radius).
Filtering termbase entries by subject code alone was tried first and gave wrong senses for the
riskiest words: *face* came back as the rake face of a cutter, *stock* as a furnace charge,
*drawing* as wire drawing, *fillet* as an aircraft wing fairing. A manual sense review per term
was the only way to keep those out, and it leaves most cells empty rather than wrong.

**Licences.** IATE: the legal notice (iate.europa.eu, "Copyright notice") says the downloadable
IATE file is not copyright protected and may be reproduced for non-commercial or commercial use;
the European Union keeps the copyright of the database structure and authorises its reproduction.
Attribution line used: *Terminology from IATE, © European Union, https://iate.europa.eu*.
TERMIUM Plus: open data of Public Services and Procurement Canada, published on the Government of
Canada open data portal; the brief for this run names the Open Government Licence – Canada.
Attribution line used: *Contains information licensed under the Open Government Licence – Canada*.
The licence page itself could not be fetched from the run's machine, so this wording still needs a
check against the licence text before the glossary is published anywhere outside this repository.
Only single native terms are copied from either source; no definition, context, observation or
note. No book or dictionary text is in the repository.

**Dropped.**
- *Wikidata labels* as a low-confidence fallback: the download was still incomplete during this
  run; no label is used.
- *Subject-code-only matching*: wrong senses, see Why.
- *64 candidate terms with no hit* in the UI strings, kept out of the files (a later extraction can
  add them to `terms-more.tsv` by hand): feed rate, ball end mill, engraving, semi-finish,
  conventional milling, safe height, onion skin, part-off, spot face, tool length offset,
  tailstock, rotary table, indexing, chips, canned cycle, toolpath simulation, scallop height,
  flowline, fillet weld, parting line, press fit, GD&T, datum feature, bar stock, billet, hardness,
  aluminium, tool orientation, headstock, face groove, inside diameter, rake, collet chuck, HSK,
  ER collet, chipbreaker, skim cut, thread wire, probe cycle, sub-program, subroutine, feed hold,
  block skip, incremental, interpolation, circular interpolation, singularity, TCP, air cut,
  engagement angle, MRR, lead-in line, floor allowance, wall allowance, keep tool down, silhouette
  edge, radius gauge, edge finder, tram, runout, deflection, chatter, built-up edge, tool life.
- *The scope of CamCraft strings*: catalog keys, `tr()`/`tf()` and UI label calls in all UI-facing
  crates, plus UI-text literals in `ui`, `ui-kit` and `simview` (labels such as
  `prop_row(ui, "Stepover", ..)` reach `tr()` inside a helper). MCP tool descriptions and error
  texts of the `app` crate outside those calls are not counted: by the header of CamCraft's
  `assets/i18n/zh-CN.toml` (NeoTech/Camcraft#853), MCP names and logs never go through the catalog.
- *Terms ranked below 300*: counted and listed, not filled.
- Languages with no public termbase here (no, hi, ja, zh-CN, tr, ar, ru, uk, ko) stay empty and
  wait for the book pass in their language files (ja, zh-CN, ar and ko have catalog rows, see
  below). IATE covers the EU languages only; TERMIUM covers fr, es and pt.

**Decided (second source: the projects' own catalogs).** The issue allows "an existing reviewed
catalog entry" as a source. SolidCraft's catalogs for our target languages (`assets/locales/ja.json`,
`zh.json` filed as zh-CN, `ar.json`; `de.json` and `ko.json`, which SolidCraft's i18n check calls
partial) at `upstream/main` 080669c391, and CamCraft's `assets/i18n/zh-CN.toml` with its header
term list at `upstream/main` 92b56d80b8, are read for each of the top 300 terms. For each term the
review records the one native word the catalog uses in the glossary's sense, with one message id
that shows it; nothing else from the catalog. The rows go into separate files per catalog
(`<lang>-solidcraft.tsv`, `zh-CN-camcraft.tsv`), same columns as the language files, one row per
term found, so the termbase files keep one row per term and no file passes 400 lines. Confidence:
`high` when the catalog uses one word in at least two messages, `medium` when it varies (the others
go in the note), when only one message shows the term, or when the catalog is partial. Where a
catalog row disagrees with the other project's catalog or with a termbase cell, both rows stay with
their sources and the note says so; we do not choose. Result: ja 116 terms, zh-CN 270 (SolidCraft
118, CamCraft 221, 69 in both), ar 122, de 113 (67 where the termbase cell is empty), ko 118; 45
disagreements (27 SolidCraft vs CamCraft in zh-CN, 18 SolidCraft de vs IATE/TERMIUM).

**Why.** Both catalogs were written and reviewed for these UIs, so they show the word the projects'
translators already settled on, in context, for the five languages with no public termbase here
(and for de beside the termbase). Keeping disagreeing rows apart is the point: a catalog can carry
the literal word that this glossary exists to catch (SolidCraft's zh and ko use the general
"settings" word for *setup*, where CamCraft's term list has 装夹), and the native speaker decides.
A script checks every cited message (it exists, its English uses the term, its translation contains
the native term), so a reader can verify each row in one lookup.

**Dropped (catalogs).**
- *Picks in another sense*, listed with the reason in `catalog_fill.py`: UI *insert* (ja, zh, ar),
  sheet-metal *tab(s)* (ja), a 3D-mouse stroke for *travel* (ja), the verb *reach* (zh, de), a
  solid *block* instead of an NC block (zh, ar, de, ko), a weld *pass* (ar), a data *table* (ar),
  curve *fit* (CamCraft). Two picks failed the citation check and are left out (ar *path*, de
  *constrain*). The review skipped terms that a catalog only uses in a UI or software sense (most
  CAM terms in SolidCraft, which has little CAM text).
- *A majority vote between sources*: it would hide the disagreements a translator needs to see.
- *Rows in the language files*: two sources per term would break one row per term and push zh-CN
  past 400 lines.
- *The other SolidCraft catalogs* (he, vi and the partial ones): not target languages of the issue.
- *Copying messages*: only the native term and the message id are recorded.

**Cost to change.** Data only. A newer catalog is a rerun of `catalog_scan.py`, the review and
`catalog_fill.py`. A new source adds rows or replaces cells in the language files and
entries in `reviewed-entries.tsv`; the scripts in `scripts/glossary/` rebuild everything from the
two public repositories and the two termbase downloads. Changing the column set touches
`write_tsv.py` and every language file, so it is cheap now and gets dearer once translators link
to cells.

**Decided (third source: the book pass, step 3).** Native terms read in the private M5 library
(technical dictionaries, native shop and drawing books, the Haas operator manuals, and Regulation
(EU) 2023/1230 on machinery in its official languages) go into one file per language,
`<lang>-books.tsv`, same columns as the language files, one row per native term and source, with the
printed page. Source ids are listed once in `book-sources.tsv` (id, kind, language, citation), so a
row reads `RO-VOICU-1989 pp. 78-79`. Confidence: `high` = a technical dictionary entry for the shop
sense, or two independent native books (or a book and a manual) agree; `medium` = one book or one
manual; `low` = an old dictionary alone, a nearby sense only, or a doubtful scan. Rows that confirm
or contradict a termbase cell or a catalog row say so in the note; both stay. After the pass, a
language-file cell that no source fills reads `no source found`, with what was searched, so the
issue's "a source or marked no source found" can be checked per cell. `book_fill.py` checks the
reviewed rows (known term, known source id, page format, no paths) and writes the files.
Romanian came first (a Romanian reviewer is waiting): the 50 highest-ranked terms.

**Why.** Separate book files keep the termbase files one row per term and leave the disagreements
visible. Printed pages, not PDF pages, are what a reader with a paper copy can check; older Romanian
school books were scanned two pages to a sheet, so their rows cite the pair.

**Licences and clean room (book pass).** From books, dictionaries and manuals only the native term
and its page are recorded, never a definition, an example or a sentence; the example sentences that
the Romanian reviewer gets are our own and are not committed. The Haas manuals are free public
downloads with no reuse licence found, so they are cited like a book (term and page only). EU legal
acts on EUR-Lex may be reused with acknowledgement of the source; the EUR-Lex legal notice itself
was not read in this pass, so its attribution wording needs a check before the glossary is
published outside this repository, as for TERMIUM. WIPO Pearl, IEC Electropedia and the JIS/GB
vocabularies were not used (no bulk reuse, or view-only). Wikidata labels (CC0) were checked for the
top 300 and left out: only ten terms match an item, and some labels carry another sense (the
Romanian label for *milling* is the grain-milling word).

**Dropped (book pass).** *PDF page numbers* where the scan shows the printed number. *Terms ranked
below 300.* *A word from memory*: a cell without a page stays `no source found`.

**Result (book pass, top 300).** Book rows: de 409 (262 terms), fr 366 (238), es 327 (228),
zh-CN 479 (235), ja 283 (214), sv 170 (151), ro 149 (142), nl 113 (105). Top 150 with any source
(termbase, catalog or book) after the pass: de 141, fr 126, es 118, sv 88, nl 69, ja 119, zh-CN
143, ro 89; every other top-150 cell of these languages reads `no source found`, which is what the
issue's "done when" asks. Sources per language, in short: de and fr the CIRP Dictionary of
Production Engineering / Wörterbuch der Fertigungstechnik volumes, German CNC and machining books,
the Routledge French Technical Dictionary and the Haas manuals; es twenty Spanish shop, drawing
and design books (Spain and Latin-American editions kept apart); zh-CN Chinese CAD, mould and
design books and Chinese CNC control manuals; ja a German-English-Japanese dictionary and Japanese
FANUC and Siemens manuals; sv the Swedish Haas manual and an English-Russian-Swedish glossary;
nl Markov's multilingual dictionary; ro Romanian school and university books.

**Clean room, manuals.** Control and machine manuals (Haas, FANUC, Siemens, GSK, ADT) are used only
as evidence of the word a native control or maker uses, one term and a page per row; nothing about
control behaviour, no code, no macro and no text is taken from them. If the owner wants manual-only
rows kept out of a published glossary, they are easy to drop by source id.

**Quality notes.** Rows from the Library of Congress Chinese-English dictionary are `low`: it prints
pinyin only, so the characters are ours. Older dictionaries (Schlomann 1908-1922) are `low` alone.
Climb and conventional milling: the EUROTRANS gear dictionary and Krar's Mexican edition use
*ascendente*/*descendente* the opposite way round; both rows stay, with a warning note.

**Decided (fourth source: SolidCraft UI strings, 31 catalogs).** For every SolidCraft catalog in
`assets/locales/` at SolidCraft commit cd69142937 (bg bs ca cs da es eu fi fr gl he hr hu id it ka
lo lv ms nb nl pl pt-BR ro ru sr sv tr uk vi zh; `nb` filed as `no`, `pt-BR` as `pt`, `zh` as zh-CN),
`solidcraft_ui_fill.py` takes the messages whose English string is exactly a glossary term (a label
such as `Chamfer`, `Bend Radius`), keeps the most common translation of those messages and cites one
message id that shows it; other translations go in the note (`catalog varies; also: ...`). These
rows go into `<lang>-solidcraft.tsv` with confidence `app UI string` and the note `CAD sense; not
shop-reviewed`: the word the app shows, in the CAD sense, which no shop has checked. For zh-CN the
reviewed file stays as it was and only the 33 terms it lacks are added. Book rows come first: where
the language has book rows, the note says `same as book` or `differs from book: ...` (es 36 / 32,
fr 46 / 18, ro 26 / 7, sv 21 / 7, nl 13 / 9). Result: 2,881 rows, 8 (eu) to 119 per language.
SolidCraft is MIT OR Apache-2.0; the provenance line of each file names the commit and the licence,
and the README carries the attribution line. Only the native word and the message id are recorded.

**Why.** Exact-match labels are cheap to check (one key, one value) and cover 30 languages that had
no catalog source; they are the words SolidCraft's users already see. They are not shop words, so
they get their own confidence value below every book or termbase row rather than `medium`.

**Dropped (UI strings).**
- *The prepared working copy as it was*: it cited, for nearly a fifth of its rows, a message whose
  translation is not the native word given (SolidCraft has no `BOSS` key in ro.json, for example; the
  word came from `cmd.plastic_boss`), and it kept rows in another sense. The files are rebuilt from
  the catalogs by the script instead, so each row can be checked in one lookup.
- *Messages in another sense*, read where SolidCraft uses the key (listed in the script): all
  `render.*`, camera and 3D-mouse messages (render *draft*, *rough*, *mirror*, *job*, ...), weld
  types (*fillet* weld, *edge* weld), clipboard *cut*, view *fit*, *home* and *projection*, the *View* ribbon tab, assembly
  *insert*, *flush* and *parallel* constraints, sheet-metal *tab*, plastic *rest*, title-block and
  render *finish*, sweep *path*, render material *roughness*, a *feature* request, and others. Terms with no message in the glossary sense get no row.
- *Messages still in English* in a catalog (for example fr 24, id 43): no row. This also drops
  words a language shares with English (French *face*, *surface*); the book rows cover those.
- *ar, de, ja, ko*: they keep their reviewed catalog files only.

**Decided (native review, Romanian).** A native Romanian machinist reviewer returned verdicts for
the 50 Romanian terms on 2026-12-17. `native_review_fill.py` records them in `ro-review.tsv`: the
term shown (from the book pass), the verdict as given, the reviewer's own term, a status
(`confirmed`, `reviewer-term`, `see-note`, `unsure`, `keep-english`) and the reviewer's note in full.
The reviewer is not named. Result: 11 confirmed, 22 reviewer-term, 3 see-note, 5 unsure, 9
keep-english (7 after the owner's decision on setup and offset).

A new status and confidence value, `keep-english`: the shops keep the English term. It is applied to
post, chain, block, lead, work offset, pocket and boss, whose `ro.tsv` cells now hold
the English term with the source `native review 2026-12-17`. The list and the statement that
Romanian shops usually adopt the English technical term come from the owner's brief for this PR; no
GitHub comment records them yet. The review supports most of them in its notes (post: no single
word; chain: the word only means a metal chain; block, boss, pocket: the Romanian word has an
everyday meaning; work offset: G54 and the others keep their CNC name; lead: not sure). For setup
and offset the reviewer gave a native word instead (amplasare, compensa). The owner decided on
2026-12-18 to use the reviewer's words for these two, so `ro.tsv` holds amplasare and compensa
(confidence high, source `native review 2026-12-17`) and they are not keep-english.

**Why.** A verdict file beside the book rows keeps the evidence apart from the sources it judges;
`keep-english` makes "use the English word" an answer a translator can find, rather than an empty
cell. The book rows are not changed: a reviewer's term without a page is not a book row.

**Dropped (review).** *Recording it in `reviewed-entries.tsv`*: that file lists termbase entry ids
only. *Replacing book rows with the reviewer's terms*: both stay; the translator reads the review
first.

**Decided (termbase gap fill, 2026-12-18).** The empty cells (`needs book source`, `no source found`)
of sv nl ro de fr es it pl cs fi da pt get a second termbase pass from two shop subsets: the IATE
2019 export filtered to mechanical engineering, metal industries and shop keywords in related
domains, and the TERMIUM Plus open data (release 2026-05-04) filtered to the mechanics, machine
tooling, metallurgy and plastics subjects. Candidates are the entries whose English term is the
glossary term (or its plural), plus a short synonym list for terms an exact match misses (tool path,
machine vice, cutting fluid, surface roughness, turnings, rotational speed, bending radius, kerf
width). Each entry was read against the `meaning` column, as in the first pass; the accepted ones
are appended to `reviewed-entries.tsv` under a `# gap fill 2026-12-18` line, with the languages kept
(`only=`, `-xx`), the native term chosen where an entry lists several (`it=utensile`), a confidence
cap (`low`, `medium`) and a note (`note=thread lead only`). `termbase_gap_fill.py` writes the cells:
same confidence rules as `fill.py`, only empty cells, never a cell that has a native term
(termbase or `keep-english`), and none of the 50 Romanian terms with a native review. Where the
language has book rows the note says `same as book` or `differs from book: ...`; both stay.
TERMIUM ids in this pass are the subset ids (`TERMIUM OH-001715`: file code and data row, six
digits), not the record positions of the first pass.

Result: 81 accepted entries, 219 cells filled: sv 19, nl 21, ro 3, de 17, fr 20, es 31, it 27,
pl 3, cs 2, fi 29, da 21, pt 26. Cells still empty in these twelve languages: 2,674 of 3,600 (sv 232,
nl 192, ro 284, de 190, fr 156, es 209, it 204, pl 294, cs 295, fi 211, da 201, pt 206; ro counts the
41 reviewed terms whose cell stays empty because the review file carries them).

**Verbs and narrow senses (gap fill).** A cell that has only the verb while the glossary term is the
feature (`countersink` in da, de, es, fi, it and nl; de `chamfer`) is `low`, and its note says `verb
form; the feature needs the noun`. A cell that covers only one sense of the meaning is at most
`medium`, and its note starts with that sense: `lead` (of a thread, not the lead-in and lead-out of a
toolpath), `sheet` (metal, not a drawing sheet), `pitch` in fi and sv (of teeth, not of a thread) and
`flank` in it (of a tooth, not of a cutting edge). It is `low` where the word names one lathe
operation and the term is wider: `roughing` in da, fi and pt, `finishing` and `turning` in fi. da
`table` is `low` because the word may mean only a table top. `test_gap_fill.py` checks that each
filled cell keeps the cap, the note and the chosen term of its line in `reviewed-entries.tsv`, that no
cell with such a note is `high`, and that a second run of the fill changes nothing.

**Why.** The first pass kept most cells empty rather than wrong. Reading the same IATE export again
per empty cell, with the shop subset's domains and the synonym list, finds entries the first pass
did not have in its candidate list (cutting fluid, machine vice, tool path) or skipped for a
language where one term of the entry is still the shop word (`utensile`, `mandrino`, `maschio` for
a mould core). The cells are still a termbase source, not a native check.

**Licences (gap fill).** The subset notes say the IATE download conditions (read 2026-12-18 by the
subset's maker) ask for the acknowledgement "Download IATE, European Union, [year]"; the README now
gives that line beside the earlier one. The TERMIUM subset notes name the Open Government Licence –
Canada 2.0 with the generic statement already used here. Both lines need the owner's check before
publication outside this repository, as before. Only native terms and entry ids are recorded.

**Dropped (gap fill).**
- *Entries in another sense*, though the native word is often the shop word: rolling and weld
  *pass*, gear-tooth *offset* and *clearance*, mechanical *chain* and *link*, a vehicle *control*,
  casting *pattern*, furnace *shell*, glass *flute* and *bend*, track and textile *gauge*, tensile-test
  *gauge length*, a spark-plug *spark gap*, a spindle *nose*, wheel-hub *boss*, rolled *section* and
  *profile* (fr kept from a lathe-work TERMIUM entry), refrigeration *coolant*.
- *IATE reliability 1 terms*, and long descriptive phrases given as a term (fi *spline*).
- *Languages of an accepted entry with a wrong word*: sv *verktyg* (glass-industry tools), sv
  *skjutmått* (a caliper) for *gauge*, it *tavolo* (furniture) for *table*, pt *buraco* for *cavity*.
- *Terms the first pass dropped on purpose* (es/pt *jaw* entry `mandíbula`, es *wire* `alambre`,
  es/pt *kerf*): kept as they were unless a different entry has the shop word (es *mordaza*,
  pt *mordente*, pt *largura do corte*).

**Decided (one file).** The issue asks for one machine-readable file. `termbase.py export` makes it from
the files here; it is not committed, because it has over 10,000 rows and the limit is 400 lines. Its
columns are rank, term, meaning, language, native_term, source, confidence, origin and note. Every row
of every source stays, in a fixed reading order: native review, books and termbases, project catalogs,
`low` rows, app UI strings. A reviewer's status (`unsure`, `see-note`, ...) stands in the confidence
column, so a native doubt comes before the sources it doubts. Only `--best` drops rows, and only when
asked. The attribution lines are in the file's header, since the file can travel without the README;
their wording still needs the check named above before publication outside this repository.

**Review repair (PR #656).** The ledger now classifies setup and offset as reviewer-term,
retaining the original verdict and reviewer wording. A native-review citation for a translated
cell is accepted only with a matching language, term and accepted reviewer term in the ledger;
an unsupported citation or a keep-English verdict cannot authorize a translation.

**Repeat import (PR #656).** The importer explicitly applies the two owner-approved Romanian
terms and requires matching reviewer-term evidence before writing either file. A conflicting or
missing review row fails without writing. The other seven English terms retain their policy.
Replaying a review preserves the shown terms, verdicts, reviewer terms and notes; the regression
imports all 50 committed review rows twice and checks both the language cells and the ledger.
The setup/offset ledger notes retain the reviewer's originally empty cells; the owner decision
stays in this record and the language-cell notes. Both committed TSVs match the import byte for
byte, so replaying the original review produces no text-only changes.
