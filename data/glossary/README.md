<!-- provenance: shop-term glossary for the CamCraft and SolidCraft translations (CamCraftLabs#593); our own text. -->
# Shop-term glossary

A list of the shop and CAD trade words in CamCraft and SolidCraft, ranked by how often the UI uses
them and how easily a literal translation goes wrong, with native terms from public termbases where
an entry matches the shop meaning, and the native terms that the two projects' own reviewed catalogs
already use.

The words most often translated wrongly are the ones with an everyday meaning: *stock* is not a
warehouse, a *setup* is not a software installation, a *pass* is not a mountain pass, a *chuck*, a
*boss*, a *draft* and a *fillet* are not what a general dictionary says. This glossary marks those
words and gives the term a machinist or designer uses, with its source.

It does not change any CamCraft or SolidCraft catalog. Native speakers who translate the catalogs
decide; this list is a reference for them. In a browser: [`/docs/glossary/`](../../docs/glossary-page.md) of the Labs site.

## Quick start: one term, or one file

```sh
python3 -I scripts/glossary/termbase.py lookup setup --lang de
python3 -I scripts/glossary/termbase.py export --out termbase.tsv
python3 -I scripts/glossary/termbase.py export --best --lang de --out termbase-de.tsv
```

`lookup` prints every native term for an English term. `export` joins all the files below into one
TSV (rank, term, meaning, language, native term, source, confidence, origin, note). Within one term and
language the rows are in the order to read them:

1. native review;
2. books, then termbases (`high` and `medium`);
3. the CamCraft catalog, then the SolidCraft catalog, then vendor manuals (`high` and `medium`);
4. `low` rows: books, termbases, catalogs, then vendor manuals in a maker's translation, then Wikidata;
5. `app UI string` rows.

`--best` keeps only the first row of each term. It is a starting point, not a decision: it hides the
disagreements, and the best source can cover a narrower sense. For German *setup* it gives *Rüsten*, and
only the note says that this is preparing the machine, not the clamping (*Aufspannung*). Read the note.
The joined file is not committed (it is far over 400 lines); make it when you need it. Its header has
the attribution lines, which need a check before the file is published elsewhere (see below).

## Files

| File | What it holds |
|---|---|
| `terms.tsv` | the top 300 terms, ranked: term, risk, domain, meaning (our words), projects, string counts per project, an example UI string |
| `terms-more.tsv` | ranks 301 and below (no termbase pass yet) |
| `terms-products.tsv` | terms of Machinability, Moldability, Make Parametric and nc2sc that the two files above lack (CamCraftLabs#756): id (`rank`, continuing the numbering; not a ranking here), term, risk, domain, meaning, products, and for `high` risk the words it gets confused with (`confused_with`). English; the translations are in the next row |
| `<lang>-products-agent.tsv` | an AI agent's translation of every term of `terms-products.tsv`, for each language that has one; same columns as `<lang>.tsv`. No source and no native check: see "Product terms" |
| `<lang>-gaps-agent.tsv` | the same for terms of `terms.tsv` and `terms-more.tsv` that our plugins use and no source fills, or fills in another sense (molding `undercut`) |
| `<lang>.tsv` | one file per target language (23 files): term, meaning, language, native term, source, confidence, note |
| `reviewed-entries.tsv` | the IATE and TERMIUM entries we read and accepted as the shop sense of a term (ids, with the languages kept and, after the `# gap fill 2026-12-18` line, the native term chosen where an entry lists several) |
| `<lang>-solidcraft.tsv` | the native term the SolidCraft catalog uses for a term, one row per term found; same columns as `<lang>.tsv`. ja, zh-CN, ar, de, ko: reviewed picks (`high`/`medium`). 31 catalogs (bg bs ca cs da es eu fi fr gl he hr hu id it ka lo lv ms nl no pl pt ro ru sr sv tr uk vi zh-CN): exact UI strings (`app UI string`, see below) |
| `<lang>-review.tsv` | a native speaker's review of the terms (ro, nl): the term shown, the verdict, the reviewer's term, a status and the reviewer's full note. `<lang>-reader.tsv`: words of readers who are no native readers, always `low` ([how both get here](../../docs/glossary-page.md#got-suggestions)) |
| `zh-CN-camcraft.tsv` | the same for CamCraft's `assets/i18n/zh-CN.toml` |
| `<lang>-books.tsv` | the book pass: native terms read in technical dictionaries, native shop books, machine manuals and the EU Machinery Regulation, one row per native term and source, with the page; same columns as `<lang>.tsv` |
| `<lang>-vendor.tsv` | a machine maker's own translation of its manual, aligned with the English edition by section, figure and table (pl, it: the 2025 Haas NGC mill and lathe manuals); same columns as `<lang>-books.tsv`, the note starts with the section (`§ 7.1.43`); always `low`, read after the books and before Wikidata |
| `<lang>-vendor-2.tsv` | pass 4: the HEIDENHAIN TNC 640, SINUMERIK 840D sl/828D and Hypertherm Powermax SYNC manuals in the makers' own translations, aligned with the English edition by section, Q parameter or contents entry (see *Pass 4* below); same columns; `high` where two independent sources agree, `medium` for one, `low` for a nearby sense |
| `rejected-senses-vendor-2.tsv` | pass-4 readings that are not offered, because the page uses the word in another sense: term, language, word, edition and page, actual sense. A record of the page, not a ban on the word; no script exports it |
| `vendor-sources.tsv` | the manual editions that the `-vendor-2` files cite (same columns as `book-sources.tsv`) |
| `<lang>-wikidata.tsv` | labels and aliases of Wikidata items (CC0) whose English description we read for the shop sense, for terms that no book filled; source `wikidata Q<id>`, always `low` (hi he id sv, and de fa fr ko no pt uk vi from the third pass) |
| `rejected-senses.tsv` | words read on a page and not accepted, because the page uses them in another sense: term, sense wanted, language, word, source and page, actual sense. No script exports this file, and a test fails when any file but the app UI strings offers such a word for that term |
| `book-sources.tsv` | the books, dictionaries, manuals and regulation that the book files cite: id, kind, language, citation |
| `<lang>-web*.tsv`, `<lang>-web.md` | terms read on open public pages, their sources and the result for the language: [web-sources.md](web-sources.md); the cards for a native reader: [questions/README.md](questions/README.md) |

Target languages: de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg. Book-only languages (no IATE or TERMIUM coverage, so no `<lang>.tsv`): el fa he id th vi; they have
`<lang>-books.tsv`, and a Wikidata or catalog file where one exists.

All files are tab-separated, UTF-8. Lines that start with `#` are comments (the first line of each
file says where it comes from). Words are in lower case, by the rules of each language: [capitals.md](capitals.md).

## Product terms ([sense guide](product-terms.md))

`terms-products.tsv` was collected by hand from the English text of the four products (rule texts,
panel and report strings, READMEs, changelogs) and from the term list of CamCraftLabs#756. `projects`
names the products whose text or planned-feature issue uses the word; a listed term that no text says
yet carries the product the issue assigns it to. `high` means that a neighbouring shop word or the
everyday meaning is a likely wrong translation; `confused_with` names it. A term that the other two
files already have is not repeated, even where a product uses it in a second sense.
`terms.tsv` also covers molding undercuts and part corners; existing native rows may cover narrower senses. Product/gap agent passes exist for 23 languages; book rows for the molding terms in ar, de, id and ja are in `<lang>-books-products.tsv` ([book pass](product-books.md)), and Wikidata labels in 28 languages in `<lang>-wikidata-products.tsv` ([Wikidata pass](product-wikidata.md)); the rest and a native check remain (CamCraftLabs#756).

`<lang>-products-agent.tsv` gives one native term for each product term, translated by an AI model from the
English meaning (pt is Brazilian usage, with the Portuguese word in the note where it differs). It is the last
step of CamCraftLabs#756, for terms that no book, termbase or catalog has filled yet. `source` names the model
and the date, and `confidence` is never `high`, `medium` or `low`, which are about a source:

| Value | Meaning |
|---|---|
| `agent` | the model gives this as the usual trade word; nobody has checked it |
| `agent-doubt` | the word describes the thing, or the model is not sure that shops say it; check it before use |

`termbase.py` puts these rows (origin `agent`) after every other row, so a sourced row replaces them as soon as
it exists. `camcraft_i18n.py` does not read them: no agent term reaches a CamCraft catalog proposal. Our own
plugins may ship them, with the notice that the translation is not natively reviewed.

## Which source comes first

Book rows (`<lang>-books.tsv`) come before the app strings of a catalog. An `app UI string` row says
only that SolidCraft's UI shows this word for this exact English label; its note says
`same as book` or `differs from book: ...` where the language has book rows. Where a native review
exists (`<lang>-review.tsv`), read it before all of them.

## How a translator uses it

1. Before you translate a string, look for its shop words in `terms.tsv` (search the term or its
   plural). The `meaning` column says which sense the projects mean; the `example` column shows a
   real string.
2. Open your language file and find the same rank. Also open the catalog files
   (`<lang>-solidcraft.tsv`, and `zh-CN-camcraft.tsv`) where your language has one: they list only
   the terms the catalog uses in the glossary sense, so a missing rank there means no catalog row. Every
   target language now has a `<lang>-books.tsv`: open it too (and
   `<lang>-books-2.tsv` for ranks 151-300 where it exists): the words that books, dictionaries and
   manuals use, with the page. Some languages also have a few `low` rows in `<lang>-wikidata.tsv`.
   Before you pick another word from a book, look in `rejected-senses.tsv`: it may be a near miss.
   Use the `native_term` when its confidence is
   `high` or `medium` **and** it fits the string. The `note` column may give a second term
   (`also: ...`) from another entry; pick the one your shop uses and tell us.
3. `needs book source` means no public termbase entry matched the shop sense. Do not fall back to
   a general dictionary or a literal word: ask a native machinist or designer, or wait for the book
   pass (below). The note says why the cell is empty:
   - `not covered by IATE or TERMIUM`: the language is in neither termbase (no, hi, ja, zh-CN, tr,
     ar, ru, uk, ko);
   - `no termbase entry in the shop sense`: entries exist, but only for another meaning;
   - `accepted entry has no term in this language`.

   A catalog or book row may fill a term that the language file leaves empty. Where two sources give
   different words, both rows stay, each with its source, and the catalog row's note says
   `differs from termbase: ...` or `differs from CamCraft: ...` / `differs from SolidCraft: ...`.
   We do not choose between them; the native speaker does.
4. Several words have a UI sense as well as a shop sense (`tab`, `link`, `control`, `bar`, `table`,
   `insert`, `orbit`, `round`, `block`). The meaning column names both; the native term is for the
   shop sense only.
5. Found a wrong term or a better one? Open an issue in CamCraftLabs with the term, the language,
   your term and your source (a book with its page, or a reviewed catalog entry). Do not paste text
   from a book or a dictionary; one term and a citation are enough.

## The book pass

`<lang>-books.tsv` gives, per term, the word that native shop books and technical dictionaries use
for the shop sense, with the source id and the printed page: `RO-VOICU-1989 pp. 78-79` means the
book `RO-VOICU-1989` in `book-sources.tsv`, pages 78-79 (older school books were scanned two pages to
a sheet, so a row can name the pair). `PDF p. N` is used when the scan shows no page number;
`p. L 165/40` is the Official Journal page of the Machinery Regulation. A term can have several rows:
two senses (`sense: ...` in the note), regional use, or sources that disagree. The note also says
whether a row confirms or contradicts the termbase cell or a catalog row (`confirms termbase`,
`differs from termbase: ...`, `differs from catalog: ...`).

| Value | Meaning (book files) |
|---|---|
| `high` | a technical dictionary entry for the shop sense, or two independent native books (or a book and a machine manual) agree |
| `medium` | one native book or one manual uses the word in the shop sense |
| `low` | uncertain: an old dictionary only (1908-1921), a nearby sense only (named in the note), or a doubtful scan. A word whose page shows it is **not** the wanted sense gets no row: it goes to `rejected-senses.tsv` |

In `<lang>.tsv`, a cell that no termbase, catalog or book fills after the book pass reads
`no source found`, and its note says what was searched. Do not read it as "no word exists": the
library has few books in some languages. Ask a native machinist.

## What the confidence values mean

| Value | Meaning |
|---|---|
| `high` | the termbase entry is filed under a machining or mechanical subject (IATE subject codes 6821 or 6816; TERMIUM subjects such as Machine-Tooling, Lathe Work, Milling, Mechanical Components, Gears, Welding, Plastics Manufacturing), the term is marked reliable (IATE reliability 3 or 4; TERMIUM "correct", "standardized" or "officially approved"), and we read the entry and found it to be the shop sense |
| `medium` | as above, but the entry is filed under another technical subject (for example Computer Graphics, Industrial Design, information technology, transport, energy) or IATE marks the term with reliability 2 |
| `low` | the termbase does not mark the term reliable, or we judged the match uncertain (for example `stock`: the entry means work material, not the raw block) |
| `needs book source` | no termbase entry matches the shop sense; the cell is empty |

For the catalog files (`<lang>-solidcraft.tsv`, `zh-CN-camcraft.tsv`):

| Value | Meaning |
|---|---|
| `app UI string` | a SolidCraft message whose English string is exactly the term (a label such as `Chamfer` or `Bend Radius`), read for the sense: messages in another sense are left out (render settings, camera moves, clipboard *cut*, view *fit*, assembly *insert*, ...; listed in `solidcraft_ui_fill.py`). The note says `CAD sense; not shop-reviewed`: it is the word the app shows, in the CAD sense, not a word a shop has checked |
| `high` | the catalog uses one word for the term, in the shop sense, in at least two messages |
| `medium` | the catalog uses several words for the same sense (the most common one is given, the others in the note: `catalog varies; also: ...`), or only one message shows the term (`one message`), or the catalog is partial (`partial catalog`: SolidCraft's de and ko) |

A catalog row says what the project's translators already use, not that it is the best shop term:
a catalog can carry a literal word that this glossary exists to catch (`setup` as a general
"settings" word, for example). Read it with the meaning column.

Confidence is about the source, not about a native check. A `high` cell still needs a native
speaker's look: a termbase entry can carry an older or a regional term. Where we saw a clearly
wrong term for one language in an accepted entry (for example a body-part word for a vise jaw), that
language was left out of the entry (`-xx` in `reviewed-entries.tsv`).

## Native review and `keep-english`

`<lang>-review.tsv` records a native speaker's verdict on each term shown to them. Romanian: 50 terms,
reviewed by a native Romanian machinist reviewer (returned 2026-12-17). Dutch: 9 terms, answered in words by a native Dutch CAM user (returned 2026-12-24; rules for the translator: `tools/docs-i18n/rules.d/nl.md`). Columns: the term shown (from
the book pass; empty where no book had one), the reviewer's verdict as given, the reviewer's own term,
a status and the reviewer's note in full.

| Status | Meaning |
|---|---|
| `confirmed` | the reviewer marked the term shown as correct |
| `reviewer-term` | the reviewer gave their own term (verdict "OK - but I'd say it differently" or "Wrong - see my term") |
| `see-note` | the reviewer disagreed and explained in the note instead of giving one term |
| `unsure` | the reviewer was not sure; their term, if any, is in `reviewer_term` |
| `keep-english` | the shops keep the English term; the reviewer's own term, if any, stays in `reviewer_term` |

`keep-english` is also a confidence value in `<lang>.tsv`: the native term is the English term itself,
and the source reads `native review <date>`. Romanian shops usually adopt the English technical term
for these: post, chain, block, lead, work offset, pocket, boss. The owner decision of
2026-12-18 accepts the reviewer terms `amplasare` for setup and `compensa` for offset;
the review importer retains these translations and their accepted ledger status.

## Sources and attribution

- **IATE** (Interactive Terminology for Europe), the public download `IATE_export_26022019.tbx`.
  Source column: `IATE <entry id>`; look the entry up at iate.europa.eu by its id. The IATE legal
  notice says the downloadable file is not copyright protected and may be reproduced for
  non-commercial or commercial use; the European Union keeps the copyright of the database
  structure and authorises its reproduction as well. Attribution: *Terminology from IATE,
  © European Union, https://iate.europa.eu*.
- **TERMIUM Plus®**, the Government of Canada's terminology and linguistic data bank, open data
  CSV files by subject (Public Services and Procurement Canada). The open data has no public record
  number, so the source column reads `TERMIUM <file code>-<record>`: the letter code at the end of
  the CSV file name and the record's position in that file, the header counted as 1 (for example
  `TERMIUM OH-94` is record 94 of `Métallurgie_Metallurgy_OH.csv`). Attribution: *Contains
  information licensed under the Open Government Licence – Canada* (see the decision file about
  checking this wording).
- **Gap fill, 2026-12-18.** Empty cells of sv nl ro de fr es it pl cs fi da pt were read again
  against two shop subsets: the same IATE 2019 export, filtered to mechanical engineering, metal
  industries and shop keywords, and TERMIUM Plus open data release 2026-05-04, filtered to the
  mechanics, machine-tooling, metallurgy and plastics subjects. Same confidence values as above. In
  this pass the TERMIUM id is the subset's: file code and data row, six digits (`TERMIUM
  OH-001715`). The IATE download conditions, as summarised with the subset, ask for the
  acknowledgement *Download IATE, European Union, 2019*. Result: 219 cells (sv 19, nl 21, ro 3,
  de 17, fr 20, es 31, it 27, pl 3, cs 2, fi 29, da 21, pt 26). Where the language has book rows the
  note says `same as book` or `differs from book: ...`. Where we found that an entry covers only
  part of the meaning, the cell is at most `medium` and its note starts with the sense it covers (for
  example `sheet metal only; not a drawing sheet`): do not use it for the other sense.
- **SolidCraft's catalogs** `assets/locales/{ja,zh,ar,de,ko}.json` (`zh` is filed here as zh-CN),
  read at `upstream/main`. SolidCraft's i18n check calls ja, zh and ar complete and de and ko
  partial. Source column: `SolidCraft <catalog file>@<short sha> <message id>`, the id being the
  JSON key of one message whose English source (`en.json`) uses the term and whose translation
  contains the native term.
- **SolidCraft's other catalogs** (`assets/locales/*.json` at SolidCraft commit cd69142937; `nb` is filed
  as `no`, `pt-BR` as `pt`). SolidCraft is licensed MIT OR Apache-2.0
  (https://github.com/bherbruck/solidcraft). Attribution: *UI terms from SolidCraft, © SolidCraft
  contributors, MIT OR Apache-2.0*. Only the native word and the message id are recorded.
- **CamCraft's catalog** `assets/i18n/zh-CN.toml` at `upstream/main`, its entries and the
  translator's term list in the header. Source column: `CamCraft assets/i18n/zh-CN.toml@<short sha>
  line <n>` or `term list (lines 8-9)`.
- **Books, dictionaries and manuals** (book pass): listed with their citations in
  `book-sources.tsv`, read in a private library. Only the native term and the page are recorded,
  never a definition, an example or a sentence. Haas operator manuals are cited the same way (term
  and page only).
- **Regulation (EU) 2023/1230 on machinery**, the official language versions on EUR-Lex. EU legal
  acts may be reused with acknowledgement of the source; the EUR-Lex legal notice was not read in
  this pass, so its exact attribution wording needs a check before the glossary is published outside
  this repository (see the decision file). Only single terms are taken from it.

From all of them, only the native term is recorded. No definition, context, observation or note was
copied.

- **Public web PDFs (second pass, 2026-12-19)**: for Hindi, where the library has no source, the
  NIMI *Machinist* trade practical book (Hindi, 2022, for the Directorate General of Training) and
  the Bureau of Indian Standards English-Hindi technical glossary, both public PDFs on the
  publishers' sites. Their text layers are broken, so the cited pages were read as page images.
  Term and page only, as for the books.
- **Wikidata** (second pass, 2026-12-19): labels and aliases of items whose English description we
  read for the shop sense, released under CC0. Source column `wikidata Q<id>`; always `low`, below
  any book. Only where no book filled the term.

## Second pass, 2026-12-19

Weakest languages first (hi id th he bg sv tr), high-risk terms first within each (climb and
conventional, feed and speed, stepover and stepdown, work and tool length offset, rapid, dwell,
peck, spot drill). It added the reviewed first-pass book rows of id th he bg tr sv, new book rows
(note `second pass 2026-12-19`), and the Wikidata rows. Some sense notes to read:

- The bg, he, tr and th first-pass words for *spot drill* name a centre drill, and the bg, he and th
  words for *peck* mean deep-hole drilling. They are in `rejected-senses.tsv`, not in the book files,
  so `lookup` and `export` never offer them.
- Eight more words are there for the same reason: tr *datum*, *lead-in*, *lead-out* and *stepover*
  (words of drilling, boring and grooving cycles), he and id *helix* (the curve, not the entry move),
  id *datum* (work zero) and hi *deburr* (the burr itself). The last was the only row of
  `hi-wikidata.tsv`, so that file has no row now. For hi id th he bg and tr a test refuses a row whose
  note says `not a ...`, `not an ...` or `not the ...`. Older rows of other languages still
  carry such notes: read the note before you use the word.
- `sense not confirmed`: the bg, th and tr words for *helix* may be the curve too, but nobody has read
  those pages again for this question. They are `low` until someone does: then a word for the entry
  move is raised, and a word for the curve goes to `rejected-senses.tsv`.
- `reason for low not recorded`: the first pass marked the row `low` without saying why. Check the page.
- `the book keeps the English term`: Indonesian and Thai books print the English CAM word
  (stepover, lead in, countersink, climb/conventional); the row gives what the book prints.
- `sense: tool length offset`, `sense: revolute joint`, ...: terms that have no rank of their own
  are filed under the ranked term (`offset`, `joint`) with the sense in the note.
- Romanian: no Romanian book keeps the English word for stepover, ramp or peck, so no
  `keep-english` row was added from books (that status stays the native reviewer's).

## Third pass, 2026-12-19

The other 22 languages (ar cs da de el es fa fi fr hu it ja ko nl no pl pt ro ru uk vi zh-CN). The
first-pass rows were read again for the high-risk senses before they came in (note
`first pass 2026-12-19`); new finds have the note `third pass 2026-12-19`.

- A word whose page shows another sense is **not** a native term here. It is in
  `rejected-senses.tsv` with the sense the page gives: centre drill for *spot drill*, deep-hole or
  percussion drilling for *peck*, a counterbore for *countersink*, and so on. A test keeps the two apart.
- A near sense that still helps a translator is `low`, and its note names the sense (`sense: burr`).
  It may not deny the wanted sense: ar *lead-in*, cs *dwell* and *helix* and no *dwell* did, so they are
  in `rejected-senses.tsv`. The test of the second pass also covers the 15 languages that got their
  first book rows here, except their older termbase rows.
- *helix* is `low` with `sense not confirmed` in ar el fa hu no pl ru uk and vi, for the same reason as in
  bg th and tr above: the word may be the curve only, and the pages were not read again. The ko rows cite
  control makers' programming manuals and were left as they were.
- `maker's translation, reads as machine-made`: the December 2025 Haas manuals in Polish and
  Italian. Such a row is always `low`, and is now in `pl-vendor.tsv` or `it-vendor.tsv` (see below).
- *Spot drill* is still blank in most languages: the books name the centre drill only.

## Haas NGC manuals in three languages, 2026-12-19

The December 2025 Haas NGC mill (96-8210 rev V) and lathe (96-8910 rev V) operator's manuals in English,
Polish and Italian have the same pages, sections, figures and tables. Each of the 57 terms of the gap
report was looked up in the English edition, and the Polish and Italian word was read at the same section,
figure or table. The high-risk senses came first: spot and centre drill, counterbore and countersink,
peck and deep-hole drilling, work offset and tool length offset, climb and conventional.

- One row per term and language in `pl-vendor.tsv` (24 terms) and `it-vendor.tsv` (26 terms): the word,
  the printed page, and the section number at the start of the note. The pass-3 rows of these manuals
  moved here from the book files.
- The text is the maker's translation and reads as machine-made, so every row is `low`. Several of its
  words are wrong for the shop sense; 23 of them are in `rejected-senses.tsv` (block `Haas NGC 2025
  alignment`): reaming words for counterbore, an uphill word for climb, a software word for setup,
  *tolerance* for an allowance, a jump for stepover.
- The manuals do not use most CAD words (tab, boss, title block, balloon, flat pattern, the joint types),
  nor countersink, conventional milling, deburr, hub, shaft, datum, weld, pipe or fit in the glossary
  sense.

## Pass 4: makers' manuals in many languages, 2026-12-19

For each term and language whose best row was missing, `low` or `medium`, the word was read at the same
place of the same edition in English and in the target language: HEIDENHAIN TNC 640 (34059x-18, cycles,
Klartext and DIN/ISO; section and Q-parameter number), SINUMERIK 840D sl/828D 08/2018 (Fundamentals and
Milling; section number; Portuguese is pt-BR) and the Hypertherm Powermax65/85/105 SYNC manual 810470
(contents entry). Rows are in `<lang>-vendor-2.tsv`; the decision file
`docs/decisions/593-glossary-pass4.md` gives the rules.

- `high` needs a second independent source with the same word: another maker, a book, IATE or TERMIUM,
  or a reviewed catalog. The note says `agrees with ...`. Two manuals of one maker count once.
- A different word from another source stays beside it: the note says `conflict: <word> (<source>)`. Read
  both; the translator chooses. `variant:` marks a longer or shorter form of the same word.
- A word that the page uses in another sense is not a row, not even a `low` one: 278 such readings are in
  `rejected-senses-vendor-2.tsv` (the gear tip diameter for *outside diameter*, a data table for *table*).
  The same word may still be offered from a page that has the glossary sense.
- Each cited page was checked against the PDF text. Pass-4 rows do not change the book files: where a
  maker's word confirms a book row, the vendor row names that row.

## How it was built

The scripts are in `scripts/glossary/` (Python 3, standard library only, run with `python3 -I`):

1. `extract_strings.py`: the English UI strings of CamCraft (keys of `assets/i18n/*.toml`,
   literals passed to `tr()`/`tf()` and UI label calls, and UI-text literals in the `ui`, `ui-kit`
   and `simview` crates) and of SolidCraft (`assets/locales/en.json`), read from `upstream/main`
   with git only.
2. `count_terms.py`: counts the strings that contain each term (whole word, plurals, space or
   hyphen variants) and ranks by `risk² × ln(2 + count)`. Risk is our judgement: high where the
   everyday meaning differs from the shop meaning, medium for technical words a literal translation
   can still miss, low for international words.
3. `iate_scan.py` and `termium_scan.py`: keep the termbase entries whose English term equals a
   term (ids, subjects, terms and reliability only).
4. `candidates.py`: prints the candidates per term for the manual review; accepted entries go
   into `reviewed-entries.tsv`.
5. `fill.py` and `write_tsv.py`: pick the best accepted entry per language and write the files.
6. `catalog_scan.py`: lists, per term and catalog, the messages whose English uses the term, with
   candidate native words, for a manual sense review (the review output, one native term and one
   message id per term, is not committed: the catalog files are its result).
7. `catalog_fill.py`: checks each reviewed pick against the catalog (the message exists, its
   English uses the term, its translation contains the native term), drops the picks in another
   sense (listed in the script), sets the confidence and writes the catalog files.
8. `solidcraft_ui_fill.py`: for 31 SolidCraft catalogs, takes the messages whose English string is
   exactly a term, leaves out the messages in another sense (listed in the script), keeps the most
   common translation (the others go in the note), compares it with the book rows and writes
   `<lang>-solidcraft.tsv` (for zh-CN it adds only the terms the reviewed file lacks).
9. `native_review_fill.py`: writes `<lang>-review.tsv` from a returned review sheet and marks the
   `keep-english` terms in `<lang>.tsv`.
10. `termbase_gap_fill.py`: fills empty cells of the twelve IATE/TERMIUM languages from the
    entries after the `# gap fill 2026-12-18` line of `reviewed-entries.tsv`, read from the two shop
    subsets; it never changes a cell that has a native term or a Romanian term with a native review.

The counts are a guide: a term is counted in every string that contains the word, in any sense.

## What waits

- **Blanks after the third pass**: every target language has book rows now, but the CAD joint types,
  *tab*, *ramp*, *balloon* and *flat pattern* are blank in most of them. Translated Haas manuals of
  the 2020 and 2023 editions would help (their site refuses automated fetches, so a person has to
  download them).
- **Hindi and Bulgarian**: no Hindi or Bulgarian shop book in the library; the Hindi rows come from
  two public PDFs, the Bulgarian rows from one 1972 dictionary. Hebrew rows come mostly from one
  book. A native machinist's review would help most here.
- **Thin sources**: sv and nl have no native shop book in the library (a Swedish Haas manual,
  multilingual dictionaries and the Machinery Regulation only), ja has dictionaries and control
  manuals only, ro has seven school and university books. Their `no source found` cells need a
  native book or a native reviewer.
- **CAM and CAD software words** (tab, link, stepover, rest machining, waterline, loft, dogbone,
  ...) are rare in books in any language; most of the `no source found` cells are these.
- Terms ranked 301 and below (pass 4 filled the ones its manuals use).
- No native speaker has reviewed the sense of the `app UI string` rows; only Romanian and, for 9 terms, Dutch have a review.
