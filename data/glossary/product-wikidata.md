<!-- provenance: how the product-term Wikidata pass was read (CamCraftLabs#756); our own words. -->
# Product terms: the Wikidata pass

This pass looks up the product terms of [terms-products.tsv](terms-products.tsv) in Wikidata (labels and
aliases, CC0), on 2026-12-23. It comes after the [book pass](product-books.md).

| File | What it holds |
|---|---|
| `<lang>-wikidata-products.tsv` | one native word per term, source `wikidata Q<id>`, always `low`; same columns as `<lang>-wikidata.tsv` |
| `wikidata-differs-products.tsv` | labels that differ from the agent translation: term, language, both words, item. For the native check; no script exports it |

## Rules

- An item is used only when its English description gives the sense of the product term. 34 terms have one.
- A term that a book fills in a language gets no row there.
- `same word as the agent translation`: the label or an alias is the agent's word (upper and lower case do not
  count). The word stays the same and now has a source. The agent's note is repeated in the row.
  No label confirmed a word that the agent file has as `agent-doubt`.
- `no other source has a word`: el, fa, he, id, th and vi have no agent file, so the label fills an empty
  cell. An AI agent chose these labels by sense. No native speaker has checked them.
- Any other label is not offered, because a `low` row comes before the agent row and would replace it. Many
  such labels are worse: the machine for the process, the coordinate system for the coordinates, a noun for a
  verb, a plural. Some may be better, so they are in the record.

A label is what volunteers wrote, and it may itself come from a translation. That is why the rows are `low`,
also where they agree with the agent.

## Terms without a row

Most product terms have no item in the shop sense. These items were found and not used:

| Term | Item | Why not |
|---|---|---|
| porosity | Q622669 | the ratio of pore volume, not the casting defect |
| chill | Q783611 | a form for metal casting, not the insert |
| punch | Q916207 | a punch struck with a hammer, not the press tool |
| macro | Q629579 | a preprocessor rule, not a control program |
| parameter, expression, formula | Q1413083, Q6498784, Q976981 | the mathematical sense, not the value field |
| decimal point | Q427968 | the separator in general, so also a comma |
| sine plate | Q1187877 | the sine bar |
| thread form | Q749400 | the thread, not its profile |
| weld line | Q7980863 | the item has no description to read |
