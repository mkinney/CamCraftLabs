---
issue: 663
summary: "Require unique block text before claiming rs274/checker agreement; preserve ambiguous and missing locations separately in comparison reports"
---

## CamCraftLabs#663 - Uncertain rs274 error locations do not establish agreement

**Decided.** The postcheck comparison harness claims line agreement only when
rs274's block text matches exactly one source line after trimming and case
normalization. A repeated or absent block goes into the additive
`rs274_unlocated` array in `compare.json`, with `rs274`, `block`, `lines`
(at most five candidates), `candidate_count` (the full count) and `reason`
(`ambiguous-block` or `block-not-found`). No checker finding is suppressed by
an unlocated error. The console shows these separately. `rs274_errors` remains
the total of `both`, `rs274_only` and `rs274_unlocated`. Existing consumers
must include the new array when accounting for interpreter errors.

**Why.** The old comparison matched every checker error on every occurrence
of the block text. With two `G1 X1` blocks and an interpreter error naming
`G1 X1`, a checker finding on the second block could be called agreement even
if the interpreter stopped at the first. Synthetic fixtures reproduce this
without importing or executing LinuxCNC code. Same-line agreement still does
not prove the tools diagnosed the same fault.

**Dropped.** Selecting the first occurrence, using the location of the checker
finding, or inferring execution order from the text: none establishes which
occurrence the interpreter meant. Counting an absent block as an ordinary
rs274-only difference also conceals uncertainty about its location.

**Cost to change.** A future harness could read an explicit interpreter source
location if one becomes available through the existing external-container
boundary. That requires fixtures proving its meaning. The comparison remains
non-blocking for differences; this change adds no dependency and changes no
G-code acceptance or emission in the Rust checker.
