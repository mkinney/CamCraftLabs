---
issue: 2
summary: "ncfacts merge CLI: claims unioned by key, disagreements flagged and kept, coverage per control"
---

## CamCraftLabs#2 - ncfacts merge CLI

**Decided.** `ncfacts merge <A> <B>` (a binary of the `ncfacts` crate, library function `ncfacts::merge`) unions two fact sets. A claim is "the same" in both sets when key, object, source and page are equal; the A line is kept. Every other claim of both sets is kept. A key held by both sets with different object sets is a disagreement and is listed (objects only in A, only in B, in both); it is not resolved. Coverage is claims, distinct subjects and distinct predicates per control, with a THIN mark under a threshold (default 10, `--thin N`). `--out DIR` writes the merged set in the sorted loader form, so it loads again.

**Why.** The issue's "Done means" asks for a merge that shows matched facts, added facts and disagreements, and says a merge must add claims and never overwrite. Same key with another source and the same object is confirmation, not conflict, so it counts as "new source" and not as a disagreement.

**Dropped.** A resolution policy (newest wins, trust level wins): it would overwrite, and v0 has one trust level. Exit code 1 on disagreement: a disagreement is a finding for a person, so the exit code reports usage and load errors only. A separate `ncfacts-merge` crate: one binary in the loader crate adds no dependency (no CLI parser; three flags are parsed by hand).

**Cost to change.** The report is printed text with no stable format yet; a JSON report is a later addition. When the schema gains `printed_page`, `url`, `source_sha256` and the wider trust levels (remaining items of CamCraftLabs#2), claim identity stays key+object+source+page, so merge keeps working. The `camcraft-ncfacts` fold-in copy does not have the merge yet.
