---
issue: 663
summary: "Compare repeated literal program paths once, preserving first-seen order"
---

## CamCraftLabs#663 - One comparison result per literal selected path

**Decided.** The saved-report comparator combines identical program paths in
its list before reading evidence, preserving first-seen order. Each literal
path produces at most one summary and one saved result, including missing-input
results. Spaces, case and path aliases retain their existing meaning.

**Why.** A repeated list entry previously repeated the same evidence and result.
Consumers counting saved results could count one program's agreement or
difference more than once. The comparator reads a single pair of evidence files
per path, so repeated entries cannot represent independent runs.

**Dropped.** Sorting would discard list order. Resolving paths would combine
aliases and symlinks and change the evidence names used by the CLI. Refusing the
list would prevent use of otherwise valid saved evidence.

**Cost to change.** Consumers that intentionally count repeated entries need a
separate run identifier and evidence layout before repeated selections can
represent independent runs. The shell runner and interpreter lane are unchanged.

**Fold-in.** Carry the comparator, regression tests and usage page into
CamCraft test tooling under the post-checker proposal for CamCraftLabs#662.
Draft issue: preserve one result per literal program selection in saved rs274
comparisons. No new dependencies; Python standard library only. This unit leaves
broader control facts, external interpreter/private-part comparisons and
CamCraft fold-in on CamCraftLabs#663.
