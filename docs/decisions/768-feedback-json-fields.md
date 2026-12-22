---
issue: 768
summary: "Refuse duplicate fields in feedback issue JSON before selecting a correction"
---

## CamCraftLabs#768 - Unambiguous feedback issue fields

**Decided.** Feedback import refuses repeated JSON object keys, including identical values, before interpreting the issue or accessing translation memory.

**Why.** A second body or issue number otherwise silently replaces the first, making the correction and its provenance ambiguous to readers of the file.

**Dropped.** Keeping the first or last value silently. Neither establishes which issue the operator intended.

**Cost to change.** Exports from `gh issue view` require no change. Handwritten ambiguous files must keep exactly one value per field. The memory format is unchanged.
