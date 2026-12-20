---
issue: 663
summary: "Warn when Haas G10 has no P entry word"
---

## CamCraftLabs#663 - Haas G10 entry word

**Decided.** Bind the existing word-presence rule to Haas G10 P. Omission in the
current block gives a warning citing the checked-in page-checked 96-8210 fact,
PDF p. 367. This reaches the shared library, command line and browser report.

**Why.** The fact requires P to select the offset entry. It specifies no alarm,
so warning severity preserves the distinction from a documented refusal.

**Dropped.** No entry range or L-dependent interpretation is inferred. Zero,
negative and fractional P values count as present. Other controls keep their
existing checks. Expressions remain subject to the existing unevaluated-block
policy. No dependency, fact text or rule engine changes are needed.

**Cost to change.** Adjust this binding and its presence/citation tests if a
new checked source establishes different omission behavior or value limits.
