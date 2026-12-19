---
issue: 567
summary: "a mold check gives a verdict (`ready`, `costly`, `cannot_be_made`) and a score; a refused part gets no score"
---

## CamCraftLabs#567 - a verdict and a score for Moldability

**Decided.** A mold check gives `ready`, `costly` or `cannot_be_made`. Any finding of severity
`will_fail` or `unsafe` gives `cannot_be_made` with no score. Otherwise the score is 100 less the
points of the costly rules; notes take none. The weights are our own choice, in
`data/mold/score.json`. The mold check JSON gains a `rating` field.

**Why.** The owner's research notes on the issue ask for a refusal, not a low score, when a part
cannot be moulded as designed. No book in them gives a numeric moldability score. Casting checks
report general process notes on every part, so notes must not lower the score.

**Dropped.** A score capped at 39 for a refused part, as Machinability has. The cost factors of
Menges (difficulty, core contour, parting steps): the check does not measure those yet.

**Cost to change.** The weights are one data file. A change to the verdict names changes the
`rating` field that scripts may read, and the pinned values in `crates/mold/tests/score.rs`.
