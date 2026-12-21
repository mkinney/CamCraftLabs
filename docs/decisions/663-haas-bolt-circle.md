---
issue: 663
summary: "Haas G70 warns on missing same-block I and L words"
---

## CamCraftLabs#663 - Haas bolt-circle words

**Decided.** Bind G70 I and L presence to warnings on Haas NGC mill,
using the existing word engine. Stored page-checked facts cite the Haas Mill
Operator's Manual, Next Generation Control, 96-8210, PDF p. 401. In our words,
I supplies the circle radius and L supplies the number of holes.

**Why.** The facts require the words but state no alarm. Prior-block words
cannot satisfy this same-block check. The library, CLI and browser share it.

**Dropped.** Numeric limits, hole geometry and drilling-cycle validation need
separate facts and checks. Zero, negative and fractional values count as
present. Expression blocks retain the existing unevaluated behavior.

**Cost to change.** Update bindings and regressions; no schema or dependency
change. This is partial coverage of CamCraftLabs#663, not a safety certificate.
