---
issue: 663
summary: "Refuse blank source programs before publishing a comparison"
---

## CamCraftLabs#663 - Require program text for comparison evidence

**Decided.** The standalone comparator refuses an empty or whitespace-only UTF-8
source program with status 2 and a diagnostic naming the source and recovery.
All selected results are computed before summaries or publication, so a blank
later program preserves the prior report and prints no successful summaries.
Nonblank sources, including programs without motion, keep their existing behavior.

**Why.** Synthetic empty source, an interpreter banner and an empty findings
array previously produced a completed comparison with zero errors. There is no
program text to support that result. Refusing it distinguishes missing program
content from a completed comparison. This is an evidence check, not a G-code
validity or interpreter-completion check.

**Dropped.** Publishing zero-error results for blank source loses that distinction.
Requiring motion would reject legitimate programs without motion.

**Cost to change.** Allowing intentional empty inputs later needs a distinct,
explicit result contract. No dependencies or output fields change here.

**Fold-in.** Move this guard and synthetic regressions with the standalone harness
into CamCraft test tooling. Proposed CamCraft issue: "Refuse blank program text
before publishing interpreter/checker comparisons." LinuxCNC stays external in
its own container; no GPL code is linked or imported.
