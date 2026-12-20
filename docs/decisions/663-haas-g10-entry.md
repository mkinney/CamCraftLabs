---
issue: 663
summary: "Haas G10 warns when its block omits the P entry selector"
---

## CamCraftLabs#663 - Haas G10 entry selector

**Decided.** Bind the existing word-presence rule to Haas NGC mill G10 P,
using the page-checked fact in data/ncfacts (Haas 96-8210, PDF p. 367).
A missing P in the current block produces a cited warning in the library,
CLI and browser. No engine or report format changes.

**Why.** The fact requires the selector but states no alarm. Presence alone
is checked; zero, negative and fractional values are not validated here.
A P in a prior block or a comment cannot supply this block's selector.
Expressions and calls retain the engine's existing not-checked behavior.

**Dropped.** An error severity without an alarm fact; rules for other controls
without checking their own facts; interpreting selector ranges from this fact.

**Cost to change.** Change the binding and regression tests. A value check
needs its own cited fact. No new dependency.
