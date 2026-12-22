---
issue: 663
summary: "Postcheck comparison returns status 2 for missing evidence while retaining partial diagnostics; completed disagreements remain non-blocking"
---

## CamCraftLabs#663 - Missing comparison evidence is an incomplete run

**Decided.** `harness/postcheck-rs274/compare.py` returns 2 when any listed
program lacks an interpreter or checker report. It still prints all results and
writes the existing JSON shape, including `missing` entries. Completed comparisons
return 0 even when the tools disagree. Use and recovery:
[missing evidence](../tools/postcheck-missing-evidence.md).

**Why.** Missing evidence previously returned success, allowing a caller to
mistake an incomplete run for a completed comparison. Evidence availability is
separate from agreement between tools. Synthetic CLI regressions demonstrate
missing interpreter, checker and both reports; existing disagreement tests retain
status 0. This checks availability only, not freshness, completeness or schema.

**Dropped.** Making all disagreements fail (the comparison lane is intentionally
non-blocking pending review). Dropping partial diagnostics (they identify the
reports that need regeneration). Changing the JSON schema (unnecessary).

**Cost to change.** Callers that intentionally compare partial runs must handle
status 2. No dependency is added and no GPL boundary changes: the interpreter
remains an external program in its own container. Fold-in target: CamCraft test
tooling, alongside the checker harness. Draft CamCraft issue: preserve missing
report failure status and these synthetic regressions when adopting the harness.
Broader control coverage and owner-program validation remain in CamCraftLabs#663.
