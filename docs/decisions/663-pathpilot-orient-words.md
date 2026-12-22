---
issue: 663
summary: "PathPilot M19 warns for each missing R and Q word"
---

## CamCraftLabs#663 - PathPilot spindle orientation words

**Decided.** Bind two existing word-presence rules for PathPilot M19, one
for R and one for Q. Each produces a warning citing its own stored
page-checked requires_word fact in PathPilot Post Processor Guidelines,
PDF p. 7. The shared library, CLI and browser report consume these bindings.

**Why.** The facts require both words. One rule with letters RQ would accept
either word. No cited alarm establishes error severity. Words must occur in
the same block; expressions retain the existing explicitly skipped behavior.

**Dropped.** Inferring numeric ranges, broaching safety or spindle hardware
capability from word-presence facts. No machine execution is validated here.

**Cost to change.** Change the control binding and its regression tests if a
new checked fact establishes a different requirement or severity. No schema
or engine changes, dependencies, or additional sources are introduced.
