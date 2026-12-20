---
issue: 663
summary: "Post checker: on LinuxCNC and PathPilot a G10 L2 or L20 whose P is missing, not an integer or outside the control's range of coordinate systems is an error (LinuxCNC 0 to 9, pp. 942 and 944; PathPilot L2 0 to 500, p. 8, L20 0 to 9, p. 9)"
---

## CamCraftLabs#663 - Post checker: the P word of G10 L2 and L20

**Decided.** A new rule kind, `offset-number`, with the L numbers it holds for and a range `min` to `max`. A G10 block whose L is one of them must have a P that is an integer in the range. LinuxCNC gets it for L2 and L20, both 0 to 9 (LinuxCNC Documentation 2.9.7, pp. 942 and 944). PathPilot gets it for L2, 0 to 500 (Tormach Knowledge Base, Programming 1100MX, p. 8), and for L20, 0 to 9 (p. 9). All four are errors: each cited fact is an `alarm_if`.

**Why.** The facts were in `data/ncfacts` and no rule used them, so the checker passed a program that sets a coordinate system the control does not have, and the control stops at that block.

**A missing P.** Counted as a finding of the same rule: a P that is not there is not an integer in the range. Each control also has a `requires_word P` fact for these blocks, which says the same.

**Category.** "state before motion", next to the check that a work offset is chosen: it is about the work offset. No new category, so the coverage table keeps its length.

**Dropped.** Haas NGC and FANUC 0i-F: their facts on G10 L2 and L20 are notes on which P selects which offset, not a refusal, so these blocks stay unchecked there. The PathPilot 24R router and plasma facts are not bound: the binding is that of the mill.

**What it can miss.** A P or L given by a parameter or an expression: the block is a macro statement, and it is listed as not evaluated, not refused. Whether coordinate system P exists on the machine is not checked beyond the range of the fact.

**Cost to change.** Four lines in two bindings; one module of 79 lines.
