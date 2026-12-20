---
issue: 593
summary: "glossary third pass: the other 22 languages after the high-risk sense review; a word the review rejected goes to `rejected-senses.tsv` with the sense its page gives, never into `native_term`, and a test keeps them apart; near senses and the machine-made 2025 Haas translations are `low`; el fa vi book-only; a catalog row no longer removes a cell's \"what was searched\" note"
---

<!-- provenance: decision record for the third shop-term glossary pass (CamCraftLabs#593); our own text. -->
## CamCraftLabs#593 - Shop-term glossary, third pass: the other 22 languages, rejected senses kept apart

**Decided.** The third pass covers ar cs da de el es fa fi fr hu it ja ko nl no pl pt ro ru uk vi
and zh-CN. It adds:

- the first-pass book rows of these languages (note `first pass 2026-12-19`), after a review of the
  high-risk senses: spot and centre drill, counterbore and countersink, peck and deep-hole drilling,
  climb and conventional, feed and speed, stepover and stepdown, work offset and tool length offset,
  rapid, dwell;
- new book and manual rows (note `third pass 2026-12-19`), term and page only;
- Wikidata rows (CC0, always `low`) for de fa fr ko no pt uk vi, only where no book filled the term;
- el, fa and vi as book-only languages, like he, id and th.

**A rejected word has its own file.** `rejected-senses.tsv` records each word that the review read on
the cited page and did not accept, with the sense the page really gives. Such a word never sits in a
`native_term` column of a book, termbase or Wikidata file, at any confidence, and no script exports the
file. A test fails if any row offers a rejected word for the same language and term, whatever its
source, note or file. The one exception is an `app UI string` row (today three: pt *boss* and
*counterbore*, ru *countersink*): it says what SolidCraft shows, from its own catalog, and is marked so.
The rejected words of the second pass are in the same file.

**Near senses.** A word for a neighbouring sense that still helps (for example the burr for *deburr*)
is `low`, and its note names the sense. A note may not deny the wanted sense: four such words (ar
*lead-in*, cs *dwell* and *helix*, no *dwell*) are in `rejected-senses.tsv`, and the second pass's test
now also holds for the 15 languages that got their first book rows in this pass. Their older termbase
rows, and the languages that had book rows before, are not changed here. The test skips two kinds of
row: agent rows (CamCraftLabs#756), whose notes tell a word from its neighbour, and catalog rows that the
cross-check marked `x-check 2026-12-19` (today ar *tap* and *weldment*), which keep the app's word.

**A doubted *helix* is `low`, not settled.** The cs, he and id words are rejected because their pages
name only the curve. The ar el fa hu no pl ru uk and vi words may be the same case, but their pages were
not read again, so they are not in `rejected-senses.tsv`. They are `low` with the note `sense not
confirmed`, as the second pass did for bg th and tr, and `camcraft_terms.resolve` proposes none of them.
The ko rows cite control makers' programming manuals and are not changed. Someone with the books settles
each word: raise it if the page shows the entry move, reject it if the page shows the curve.

**Maker translations.** The December 2025 Haas mill manual was read page against page in English,
Polish and Italian. Its Polish and Italian text reads as machine-made, so its rows are `low`. Two of
its words were rejected: the Polish name for peck drilling means percussion drilling, and the Italian
tool type for spot drill means centre drilling.

**The "what was searched" note stays.** `book_fill.py` no longer changes a `no source found` cell
when only a catalog row covers the term. Before, a catalog row removed the note.

**Why.** A translator who takes a wrong word from a `low` row makes the same mistake as one who takes
it from a `high` row, because a list of terms is read without its notes. A wrong drill or a wrong
offset costs more than a blank cell.

**Dropped.** Counting a centre-drill word as *spot drill* where the manual has no other word.
Guessing the addresses of Haas translations that no search result showed.

**Cost to change.** Rows are plain TSV, and `rejected-senses.tsv` and the Wikidata files can be
dropped as a whole. No native speaker has checked any new word. A native review replaces these rows'
confidence, as `ro-review.tsv` does for Romanian.
