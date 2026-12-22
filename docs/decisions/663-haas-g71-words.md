---
issue: 663
summary: "Warn on missing Haas G71 radius, spacing and hole-count words"
---

## CamCraftLabs#663 - Haas G71 word presence

**Decided.** Bind same-block word-presence warnings for G71 I, K and L.
The library, CLI and browser share the existing word engine. No dependency
or schema change.

**Why.** Stored page-checked Haas 96-8210 Rev V facts at PDF p. 402
require these three words. This is our description of the stored facts;
no manual text is copied. The facts establish no alarm, so findings warn.

**Dropped.** Reusing prior-block values, validating numeric ranges or hole
geometry, or evaluating expressions. Any numeric value supplies a word;
expression blocks remain skipped. Presence does not establish safe output.

**Cost to change.** Value or geometry validation requires further supported
facts and regression tests. Fold-in targets CamCraft test tooling through
its postcheck binding loader. Draft CamCraft issue: integrate cited Haas G71
word-presence warnings and tests. The maintainer decides fold-in. Broader
fact coverage, external interpreter/private-part comparisons and fold-in
remain on CamCraftLabs#663.
