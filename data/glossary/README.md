<!-- provenance: shop-term glossary for the CamCraft and SolidCraft translations (CamCraftLabs#593); our own text. -->
# Shop-term glossary

A list of the shop and CAD trade words in CamCraft and SolidCraft, ranked by how often the UI uses
them and how easily a literal translation goes wrong, with native terms from public termbases where
an entry matches the shop meaning.

The words most often translated wrongly are the ones with an everyday meaning: *stock* is not a
warehouse, a *setup* is not a software installation, a *pass* is not a mountain pass, a *chuck*, a
*boss*, a *draft* and a *fillet* are not what a general dictionary says. This glossary marks those
words and gives the term a machinist or designer uses, with its source.

It does not change any CamCraft or SolidCraft catalog. Native speakers who translate the catalogs
decide; this list is a reference for them.

## Files

| File | What it holds |
|---|---|
| `terms.tsv` | the top 300 terms, ranked: term, risk, domain, meaning (our words), projects, string counts per project, an example UI string |
| `terms-more.tsv` | ranks 301 and below (no termbase pass yet) |
| `<lang>.tsv` | one file per target language (23 files): term, meaning, language, native term, source, confidence, note |
| `reviewed-entries.tsv` | the IATE and TERMIUM entries we read and accepted as the shop sense of a term (ids only) |

Target languages: de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg.

All files are tab-separated, UTF-8. Lines that start with `#` are comments (the first line of each
file says where it comes from).

## How a translator uses it

1. Before you translate a string, look for its shop words in `terms.tsv` (search the term or its
   plural). The `meaning` column says which sense the projects mean; the `example` column shows a
   real string.
2. Open your language file and find the same rank. Use the `native_term` when its confidence is
   `high` or `medium` **and** it fits the string. The `note` column may give a second term
   (`also: ...`) from another entry; pick the one your shop uses and tell us.
3. `needs book source` means no public termbase entry matched the shop sense. Do not fall back to
   a general dictionary or a literal word: ask a native machinist or designer, or wait for the book
   pass (below). The note says why the cell is empty:
   - `not covered by IATE or TERMIUM`: the language is in neither termbase (no, hi, ja, zh-CN, tr,
     ar, ru, uk, ko);
   - `no termbase entry in the shop sense`: entries exist, but only for another meaning;
   - `accepted entry has no term in this language`.
4. Several words have a UI sense as well as a shop sense (`tab`, `link`, `control`, `bar`, `table`,
   `insert`, `orbit`, `round`, `block`). The meaning column names both; the native term is for the
   shop sense only.
5. Found a wrong term or a better one? Open an issue in CamCraftLabs with the term, the language,
   your term and your source (a book with its page, or a reviewed catalog entry). Do not paste text
   from a book or a dictionary; one term and a citation are enough.

## What the confidence values mean

| Value | Meaning |
|---|---|
| `high` | the termbase entry is filed under a machining or mechanical subject (IATE subject codes 6821 or 6816; TERMIUM subjects such as Machine-Tooling, Lathe Work, Milling, Mechanical Components, Gears, Welding, Plastics Manufacturing), the term is marked reliable (IATE reliability 3 or 4; TERMIUM "correct", "standardized" or "officially approved"), and we read the entry and found it to be the shop sense |
| `medium` | as above, but the entry is filed under another technical subject (for example Computer Graphics, Industrial Design, information technology, transport, energy) or IATE marks the term with reliability 2 |
| `low` | the termbase does not mark the term reliable, or we judged the match uncertain (for example `stock`: the entry means work material, not the raw block) |
| `needs book source` | no termbase entry matches the shop sense; the cell is empty |

Confidence is about the source, not about a native check. A `high` cell still needs a native
speaker's look: a termbase entry can carry an older or a regional term. Where we saw a clearly
wrong term for one language in an accepted entry (for example a body-part word for a vise jaw), that
language was left out of the entry (`-xx` in `reviewed-entries.tsv`).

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

From both, only the native term is recorded. No definition, context, observation or note was
copied.

Wikidata labels were planned as a low-confidence fallback; the download was not complete during
this pass, so none are used.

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

The counts are a guide, not an exact measure: a term is counted in every string that contains the
word, in any sense.

## What waits

- **Book pass** (step 3 of CamCraftLabs#593): fill the empty cells, and check the termbase cells,
  from the technical dictionaries and native shop books in the M5 library, with book, edition and
  page. That pass also covers the languages that no public termbase here has.
- Terms ranked 301 and below.
