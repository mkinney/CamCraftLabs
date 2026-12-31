---
issue: 1601
summary: "The script calls that read the kept panel are refused without a current check, as the review of PR #1598 found: the #1597 file says which still work and which are refused, and the lists.rs comment says the step into the workspace clears the panel of an unchecked design"
---

## CamCraftLabs#1601 - What the code does with a script call on an unchecked design

**Decided.** Correct the record, not the code. `1597-unchecked-design.md` now says which script calls still
work without a current check and which are refused (the entry of this PR that edits it, as CamCraftLabs#1601
asks), and the comment at the top of `crates/moldability-plugin/src/lists.rs` says what the step into the
workspace does now: it clears the panel of a design without a current check and draws the page without one,
and only on the checked design does it write over the panel without clearing.

**Why.** The review of PR #1598 (CamCraftLabs#1601) found the sentence "A call from a script is no press: it
works as before" no longer true of the entries that read the kept panel: Machinability's `load` wants the
current rating (`component.rs`), and Moldability's `current` compares the design too, not only the shape
(`component/drawn.rs`), so a script call of `step-back`, `step-next`, `step-why`, `step-other` or `show-all`
on such a design is refused. The refusal is the point of CamCraftLabs#1597: the rows of another design's
check must not act on the open design. The lists.rs comment still said the step into the workspace "does not
clear it", which CamCraftLabs#1598 stopped doing on a design without a current check.

**Dropped.** Giving scripts the old behaviour back, reading the kept panel of a design without a current
check: it would let a script draw the rows of another design's check onto the open design, which is what
CamCraftLabs#1597 stopped, and the issue offers the record as the first way.

**Cost to change.** None in code. A later change of the entries above, or of the step into the workspace,
would need this file, the #1597 file and the lists.rs comment to say so again.
