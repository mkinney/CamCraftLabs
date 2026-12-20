---
issue: 663
summary: "Post checker: on Haas a G31 block with no F word of its own, or with no X, Y, Z, A, B or C word, is an error (96-8210, p. 372); \"probe moves\" is now covered on Haas; the other controls get no G31 word rule"
---

## CamCraftLabs#663 - Post checker: the words of a G31 block on Haas

**Decided.** `skip.rs` checks each G31 block on a control whose binding has the rules. On Haas NGC mill (Operator's Manual 96-8210, p. 372) a G31 block needs an F word in the same block (`skip-feed`) and at least one of X, Y, Z, A, B and C (`skip-axis`). Both are errors. The F of an earlier block does not count: the fact asks for F on the G31 block, and G31 is one-shot (p. 373). A word with an expression (`F#101`) counts as present, and such a block is still checked for the other word: `G31 Z#100` is a `skip-feed` error, though the line itself is not evaluated. A G31 inside an O-word branch or loop is not checked, like every block there. With these two rules the category "probe moves" is covered on Haas; the third Haas G31 fact (not under cutter compensation, p. 373) was already bound as `code-under-comp`.

**Why.** The facts were in `data/ncfacts` and no rule used them, so "probe moves" was "not covered" on Haas. A G31 without F takes a feed that the program does not show at the probe; the control refuses it, and the checker passed it.

**Dropped.** The same rules for FANUC 0i-F: its facts for G31 give only the group and what it is. LinuxCNC and PathPilot: G31 is not their probe code. Checking that the probe is on (M59 P3, p. 373): that is a note, not a rule, and the probe can be switched on outside the program.

**What it can miss.** If the control in fact accepts a modal F at G31, a program that sets F earlier gets an error it does not need; the cited fact says the F belongs on the G31 block, so the checker follows it.

**Cost to change.** Two rules in the binding.
