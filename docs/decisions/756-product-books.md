---
issue: 756
summary: "Product-term book pass: new <lang>-books-products.tsv kind read as books; near-sense readings are a record, not low rows, so they never outrank the agent word"
---

<!-- provenance: decision record for the product-term book pass (CamCraftLabs#756); our own text. -->

## CamCraftLabs#756 - Product terms: book rows from native mold sources

**Decided.** The molding and casting terms of `terms-products.tsv` get book rows in files of their
own, `<lang>-books-products.tsv`, with their new sources in `book-sources-products.tsv` and the
readings that are not offered in `rejected-senses-products.tsv`. `termbase.py` reads the new kind
as origin `books`, so a sourced word comes before the agent translation in `lookup` and
`export --best`. Rows are `medium` (one source) or `high` (two independent sources agree; two
editions of one book count once). The first sources: ar, de, id and ja mold books and rules
(see `data/glossary/product-books.md`).

**Why a record instead of `low`.** The termbase orders a `low` book row above any agent row. The readers
returned 36 near-sense readings; as `low` rows, 15 of them (an injection point for *gate*, sprue
waste for *sprue*, a machine core-pull drive for *side action*) replaced the agent word as the best
row in ar, de and ja. So a reading in a near sense is written to the record with the sense named, and is not offered.
The same holds for a doubtful reading, and for an English word that a book keeps (*lifter* in Arabic)
where the language has an agent word and the books give no native one.

**Why new files.** AGENTS.md ("No shared lists"): `<lang>-books.tsv` and `book-sources.tsv` are
edited by other passes, so this pass adds its own files, as pass 4 did with `-vendor-2`.

**Format others depend on.** `<lang>-books-products.tsv` has the columns of `<lang>-books.tsv`;
the note starts with `book pass 2026-12-23`. Tests check rank, language, a listed source with a
page, `high` or `medium` only, that every row reaches the termbase, and that no English word
displaces an agent word.

**Cost to change.** Drop the three file kinds and the `books-products` entry in `termbase.LANG_FILE`
and `ORIGIN`; the agent rows are then the best rows again, as on main.
