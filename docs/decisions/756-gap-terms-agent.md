---
issue: 756
summary: "Agent words for older glossary terms that the plugins use and no source fills go in <lang>-gaps-agent.tsv, last in order like the product terms"
---

<!-- provenance: decision record for the agent translations of older glossary terms (CamCraftLabs#756); our own text. -->
## CamCraftLabs#756 - Older terms without a word, the agent pass

**Decided.** `data/glossary/<lang>-gaps-agent.tsv` holds an AI translation of terms of `terms.tsv` and
`terms-more.tsv`, with the columns, `source` and `confidence` values of `<lang>-products-agent.tsv`
([756-product-terms-agent.md](756-product-terms-agent.md)). `termbase.py` reads both files as origin
`agent`, after every other row; `camcraft_terms.resolve` reads neither. A row is there for one of two
reasons:
- a text of our plugins uses the term and no source gives a word for it;
- a source gives the word for another sense only. This is `undercut` in cs hu ro ru tr: the source is a
  turning manual and means the relief groove, and the molding checks mean the shape that locks a part in
  the mold. The note says so.

**Why.** The plugin catalogs (#711, #742) need *cavity*, *core*, *casting* and *feature* as much as the
product terms, and half of the target languages had none of the first two.

**Dropped.**
- *All missing words of the older terms* (more than 3,000): most are CAM toolpath words that no plugin
  text uses. The book pass should fill them.
- *Rows in `<lang>-products-agent.tsv`*: that file is the exact list of `terms-products.tsv`.
- *A second `undercut` in the term list*: a test refuses a term twice, and one entry has both senses.
- *A word that a reader rejected, or a near form of it*: Czech *pocket* and *spot drill* in ar bg hu ru tr uk
  stay empty. The words that the model gives are the ones a reader found in another sense
  (a bearing pocket; the center drill).
- *An agent row before a sourced row of the wrong sense*: the order stays simple. A translator of a
  molding text reads the notes, as `data/glossary/README.md` asks; `export --best` still gives the groove.
