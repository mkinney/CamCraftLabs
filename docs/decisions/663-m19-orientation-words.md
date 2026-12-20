---
issue: 663
summary: "Warn when LinuxCNC M19 omits R or Q, using the existing word rule"
---

## CamCraftLabs#663 - M19 orientation word presence

**Decided.** Bind two existing word-presence rules for LinuxCNC M19, one
for R and one for Q. Both cite the checked-in page-checked `requires_word`
fact, LinuxCNC Documentation (PDF), p. 980. The shared library, CLI and web
binding warn when either word is absent from the current block.

**Why.** The fact lists both words in the orientation syntax. Separate rules
require both rather than accepting either. Use warning severity because this
fact does not specify an alarm. Values of zero count as present.

**Dropped.** No range, timeout semantics, HAL configuration, hardware support,
or behavior on other controls is inferred. Expressions retain the existing
unevaluated-block behavior. Earlier blocks and comments cannot supply words.

**Cost to change.** Different requirements need a cited control fact and
updated binding tests; no new rule kind or dependency is introduced.
