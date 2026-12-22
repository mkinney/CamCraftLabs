---
issue: 663
summary: "Warn on Haas G12/G13 blocks missing the I radius word"
---

## CamCraftLabs#663 - Haas circular-pocket radius presence

**Decided.** Bind the existing word-presence check separately to Haas G12 and
G13, requiring I in the current block. Cite the existing page-checked
`requires_word I` facts from Haas Mill Operator's Manual, Next Generation
Control, 96-8210, Rev V (2025-12), PDF p. 368. These facts describe the initial
circle radius, or the finish radius when K is omitted. This is our wording.

**Why.** The library, CLI and browser previously gave no missing-radius warning.
The facts state a required word without specifying an alarm, so use warning
severity. Presence does not validate a radius, depth, feed, tool size or path.
Expression blocks remain listed as unevaluated by the existing engine.

**Dropped.** Inferring I from an earlier pocket, checking radius ranges or
claiming that a pocket is safe: those require additional behavior and facts.
No fresh manual reading or machine run is claimed.

**Cost to change.** Adjust the two bindings and regression tests if the sourced
contract changes. No engine, dependency or schema change is introduced.
