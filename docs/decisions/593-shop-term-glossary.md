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
- *The CamCraft zh-CN catalog's term list* as a zh-CN source: the brief limited this pass to
  public termbases; it is a natural source for the next pass.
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
  wait for the book pass. IATE covers the EU languages only; TERMIUM covers fr, es and pt.

**Cost to change.** Data only. A new source adds rows or replaces cells in the language files and
entries in `reviewed-entries.tsv`; the scripts in `scripts/glossary/` rebuild everything from the
two public repositories and the two termbase downloads. Changing the column set touches
`write_tsv.py` and every language file, so it is cheap now and gets dearer once translators link
to cells.
