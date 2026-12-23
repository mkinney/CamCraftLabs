---
issue: 756
summary: "Product-term Wikidata pass (CC0): new <lang>-wikidata-products.tsv kind, always low; a label is offered only where it is the agent's word or the cell was empty, other labels are a record"
---

<!-- provenance: decision record for the product-term Wikidata pass (CamCraftLabs#756); our own text. -->

## CamCraftLabs#756 - Product terms: Wikidata labels

**Decided.** The product terms get Wikidata rows in files of their own, `<lang>-wikidata-products.tsv`, which
`termbase.py` reads as origin `wikidata`. Rows are always `low` and cite the item. A label is offered only
where it is the same word as the agent translation, or where the language has no word at all. A label that
differs from the agent word goes to `wikidata-differs-products.tsv`, which no script exports.

**Why.** The termbase orders a `low` row above any agent row. Of the labels that differ, many are worse words
(the machine for the process, a plural, a noun for a verb), so offering them all would replace good words.
This is the rule of `756-product-books.md` for near senses.

**Source.** Wikidata labels and aliases are CC0. Only the word and the item id are recorded. The export header
already names Wikidata.

**Format others depend on.** The columns are those of `<lang>-wikidata.tsv`; the note starts with
`Wikidata pass 2026-12-23`. Tests check rank, meaning, item id, `low`, and that no row changes a best word.

**Cost to change.** Drop the two file kinds and the `wikidata-products` entry in `termbase.LANG_FILE` and
`ORIGIN`; the agent rows are then the best rows again.
