---
issue: 768
summary: "Refuse lone surrogates in persisted translation-memory records"
---

## CamCraftLabs#768 - Unicode in persisted memory

**Decided.** Refuse lone surrogates in every string field of a loaded memory
record, including each other-sense term, before hashing or using the record.
Report the filename, line and field without echoing the invalid value.

**Why.** JSON escapes can represent isolated surrogate code points that UTF-8
cannot encode. Accepting them defers failure until hashing, rendering or saving,
where the record location may be lost. This is our own input-validation choice.

**Dropped.** Silently replacing or removing characters could change a translation
or its provenance. Valid Unicode, including decoded surrogate pairs, is accepted.

**Cost to change.** Existing malformed memories require correction from verified
text. No field or schema version changes. Fold-in needs CamCraft review.
