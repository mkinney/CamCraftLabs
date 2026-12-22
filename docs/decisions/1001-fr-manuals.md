---
issue: 1001
summary: "French manuals pass: fr-manuals.tsv reads the French control and machine manuals for the shop sense; high only when two independent sources agree"
---

<!-- provenance: decision record for the French manuals glossary pass (CamCraftLabs#1001); our own text. -->
## CamCraftLabs#1001 - French control and machine manuals read for the shop sense

**Decided.** The new file `data/glossary/fr-manuals.tsv` holds one native term per row, with the
columns of `fr-books.tsv` (`rank term meaning language native_term source confidence note`),
`language` is `fr` on every row, and `source` is the manual id and the printed page. The 15 manuals
enter `book-sources.tsv` as `manual` rows with maker, title, edition and the first 8 hex digits of
the PDF's SHA-256. Confidence follows the pass-4 rule: `high` only where a second independent source
(another maker or another book) agrees and the note names it; one source gives `medium`; where a
manual uses another word than the glossary, both stay and the note says who uses which. A term whose
word is not found on any page in the shop sense gets no row.

**Why.** 184 of the 497 French terms had only a machine translation behind them (CamCraftLabs#1001),
and the French control and machine manuals of the local knowledge base had never been read for the
glossary. Every candidate was searched with its variants, the hit page was read, and the word was
accepted only where the page uses it in the shop sense; OCR-damaged text was not copied. The molding
and CAD terms of the machine-translation list stay without rows, as the issue expects: these manuals
are milling, turning and G-code manuals.

**Dropped.** `tilting table` gets no row: no page uses *table inclinable*; Hermle writes *orientable
et inclinable* of its circular-table option and Anilam *table rotative / basculante* for 5-axis
work, and neither is the term. The rejected words *approche* (lead-in) and *dégagement* (lead-out)
were not reused. Near-misses were left out: *soufflage* (air blast) appears only as maintenance and
taper cleaning, Anilam's *marquage* means highlighting a block, and *paramètre* in these manuals is a
machine parameter, not a design parameter. The agent word *pièce moulée* for casting is not used:
the manuals say *fonderie*.

**Cost to change.** `scripts/glossary/termbase.py` does not read `fr-manuals.tsv` yet; folding it
into `lookup` and `export` needs a new file kind there and a test for it. The rows copy `rank`,
`term` and `meaning` from `terms.tsv`, `terms-more.tsv` and `terms-products.tsv`, so a renumbering
of those files touches this one too.
