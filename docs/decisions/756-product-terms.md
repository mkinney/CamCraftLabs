---
issue: 756
summary: "Product terms of the glossary (Machinability, Moldability, Make Parametric, nc2sc) in their own file, English first"
---

<!-- provenance: decision record for the product terms of the shop-term glossary (CamCraftLabs#756); our own text. -->
## CamCraftLabs#756 - Product terms in the glossary, step 1: English

**Decided.** The new terms go in their own file, `data/glossary/terms-products.tsv`, with the columns
`rank term risk domain meaning projects confused_with`. `rank` continues after `terms-more.tsv` and
serves as the id. `risk` is `high` exactly when `confused_with` is filled. A test refuses a term that
`terms.tsv` or `terms-more.tsv` already has (ignoring case, spaces, hyphens and a plural s).
Definitions are our own words; no book, manual or dictionary text was read or copied for them.

**Why.** `terms.tsv` is tied to the 300 ranked terms that every language file repeats, and
`terms-more.tsv` carries UI string counts that these terms do not have. A separate file leaves the
language files and their tests unchanged until step 2 fills them.

**Dropped.**
- *Appending to `terms-more.tsv`*: it has no column for the confused word, and string counts of zero
  would say something untrue.
- *A second entry for a second sense*: `probing`, `undercut`, `core`, `draft`, `parting` and `lead`
  are already in the glossary. Some of those meanings describe only the machining sense (for example
  `undercut` and `parting`); step 2 must check the molding sense, or a later change widens the meaning.
- *Updating the `projects` column of existing terms* with the four products: not part of this step.
