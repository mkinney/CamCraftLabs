---
issue: 768
summary: "Compare prose control and machine identifiers in built translation checks"
---

## CamCraftLabs#768 - Preserve identifiers in page comparisons

**Decided.** Apply the existing segment-level NAME matcher and occurrence
counter to prose in built-page comparisons, including check-pair. Code,
links and other protected spans retain their separate checks. No dependency
or data format changes.

**Why.** The page check accepted G92 changed to M92 because numbers alone
match. Synthetic CLI regressions also reproduce AGIE_QN2 and PUNCH40
letter substitutions. Technical instructions must preserve these names.
This is our own implementation and synthetic text; no control behavior
or proprietary output was consulted.

**Dropped.** Expanding the identifier grammar or guessing technical meaning
would add policy beyond the existing segment check. Counting every word
would reject legitimate translations.

**Cost to change.** Update the shared comparison and its regressions if the
identifier grammar changes. This check cannot establish machining safety
or replace language review. Carry both checks into CamCraft together.
