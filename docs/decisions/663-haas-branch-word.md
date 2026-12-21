---
issue: 663
summary: "Warn when Haas M96 has no P target word"
---

## CamCraftLabs#663 - Haas branch target word

**Decided.** Bind M96 P presence on Haas NGC mill to the stored page-checked
`requires_word` fact, Haas Mill Programming Workbook (2015), p. 131.
The library, CLI example and browser report issue a warning for its absence.

**Why.** The fact identifies P as the target block number. It establishes no
alarm, so absence warrants a warning. The existing word engine checks the
same block, ignoring comments; expression blocks remain unevaluated.

**Dropped.** No target existence, Q input, numeric range, or branch execution
validation: this binding establishes presence only. No change on other controls.
The stored fact was checked; the manual page was not independently reopened.

**Cost to change.** Revise this binding and its regression tests if a reviewed
fact establishes stronger requirements. No dependency or schema changes.
Fold into CamCraft test tooling with the existing postcheck crate, as planned
in the original CamCraftLabs#663 decision. External interpreter comparison,
private test parts and remaining fact coverage stay on CamCraftLabs#663.
