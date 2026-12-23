<!-- provenance: how the product-term book pass was read (CamCraftLabs#756); our own words. -->
# Product terms: the book pass

The product terms of [terms-products.tsv](terms-products.tsv) had only agent translations
(`<lang>-products-agent.tsv`). This pass reads native mold books and rules for the molding and
casting terms (ranks 399-475 and 568), on 2026-12-23.

| File | What it holds |
|---|---|
| `<lang>-books-products.tsv` | one native word per row with the source id and the printed page (`PDF p. N` where the scan prints none); same columns as `<lang>-books.tsv` (ar, de, id, ja) |
| `book-sources-products.tsv` | the books and rules that these files cite and `book-sources.tsv` lacks, with the first 8 hex digits of the PDF's SHA-256 |
| `rejected-senses-products.tsv` | readings that are not offered: a word the page uses in another sense, only in a near sense (`near sense: ...`), in a doubtful one (`doubtful: ...`), or an English word with no native word beside it. A record of the page, not a ban on the word; no script exports it |

`termbase.py` reads `books-products` rows as origin `books`, so a sourced word now comes before
the agent word in `lookup` and `export --best`. The agent row stays, below it.

## Rules

- `medium`: one source uses the word in the sense of `terms-products.tsv`. `high`: two independent
  sources agree (`agrees with <id> p. N` in the note). Two editions of one book count once.
- A word that fits only a near sense is not a row: `low` would still be offered above the agent
  word, so it goes to `rejected-senses-products.tsv` with the sense named.
- `the book keeps the English term`: the native text uses the English word (common in the
  Indonesian and Arabic mold books). It is a source for keeping the English word, not a decision:
  where the language has an agent word and the books give no native one, the English word goes to
  the record, so the agent word stays the best row.
- `colloquial`: Egyptian Arabic course notes; a translator for a formal text may prefer the other row.
- No sentence of a book is copied, only the word.

## Sources read

- ar: Damascus University mold design book (already in `book-sources.tsv`), English-Arabic course
  notes on mold design, and a slide set on injection machine parts.
- de: one mold design book in two editions (count once) and the DGUV rule for injection molding.
- id: the IMDIA mold design textbook (already in `book-sources.tsv`).
- ja: two Japanese government skill-test standards (mold making; plastic molding). They list subject
  names, so they cover the process, defect and setting words, not the mold parts.

## Not yet done

- The casting terms (ranks 462-475): none of these sources covers them.
- The other product terms (machining checks, sheet metal, parameters, cutting processes) in every
  language, and the molding terms in the other languages. The French moulage guide in the library
  could not be opened by the reader (file too large) and was not read.
- Vendor manuals for the product terms; a native check of every row. Wikidata: [its own pass](product-wikidata.md).
