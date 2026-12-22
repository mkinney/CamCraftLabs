---
issue: 979
summary: "STEP replay rejects non-object scripts and non-object command entries as pair failures, preserving batch continuation and the CI summary"
---

## CamCraftLabs#979 - Keep malformed STEP replay scripts local to their pair

**Decided.** Validate the script root as an object before looking for `commands` or
`design`. The selected nonempty list must contain only objects. Raise the existing
`CheckError` with the script filename for malformed input, so the batch records a
failure, continues with later pairs and writes its existing CI summary. This enforces
the command-script shape already documented in CamCraftLabs#952; command semantics
and geometry comparison remain delegated to SolidCraft.

**Why.** A valid JSON root such as `[]` previously raised `AttributeError` and stopped
the batch before the later pairs or summary. Non-object list entries could also escape
the pair-error path when converted to dictionaries. Subprocess regressions cover both
inputs followed by a valid pair. This concerns a reconstruction check's acceptance
boundary, so it is recorded as a critical decision.

**Dropped.** Catching every exception at the batch boundary would hide checker defects.
Skipping malformed entries could silently compare an incomplete reconstruction.

**Cost to change.** Any future script shape must update the reader and malformed-input
regressions together. This adds no fields, dependency or geometry tolerance.
