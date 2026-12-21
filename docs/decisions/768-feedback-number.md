---
issue: 768
summary: "Refuse nonpositive feedback issue numbers before recording review provenance"
---

## CamCraftLabs#768 - Feedback issue number validity

**Decided.** The feedback JSON reader requires a positive integer issue
number, excluding booleans. This applies to previews and accepted feedback.

**Why.** Zero and negative integers previously passed the reader and could
be recorded in translation memory as `feedback CamCraftLabs#0` or a negative
reference. These cannot identify a GitHub issue. A regression exercises the
CLI and checks that malformed numbers leave the memory unchanged.

**Dropped.** Coercing strings or floats would hide malformed exports.
Network verification of issue existence or authorship is outside the local
importer's scope; a positive number remains a caller claim.

**Cost to change.** Producers with invalid numbers must re-export the
intended issue. Existing records are not migrated. CamCraft fold-in should
retain the validation and tests while reviewing repository attribution.
