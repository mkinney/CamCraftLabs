---
issue: 636
summary: "machinability MACH-HOLE-CROSS: Bralla's pages come from the issue and stay `source_checked: false` until read; the bad case is a wall gone over 170 degrees on one side (our own limit), so two holes whose axes cross are not it; a hole is any cylinder with a whole ring at some depth"
---

## CamCraftLabs#636 - machinability: holes that cross another feature or end on a curved face

**Decided.**

1. **The source stays unchecked.** MACH-HOLE-CROSS cites Bralla (2nd ed.), pp. 4.49-4.50 and 4.52, as the issue gives them. The job that wrote the rule had no copy of the book, so `source_checked` is false, a finding says "(page not yet checked)", and `PAGES_NOT_YET_READ` in `tests/sources.rs` names the rule.
2. **What "point in solid material" means.** The bad case is a wall that is gone over 170 degrees or more in one opening, for more than 0.1 x the diameter in depth. Two holes whose axes cross open each other on two opposite sides: the point is not pushed to one side, and the issue's own example calls it solid. For two holes it is bad only when it is bad for both.
3. **A hole needs a whole ring.** A cylinder under 300 degrees still counts as a hole when some depth has the whole ring, so a deep pocket beside a hole does not hide it; a slot end, a pocket corner or a corner relief never counts.
4. **A wall with draft is a side, not an end.** A flat or conical wall that leans less than about 44 degrees from the axis (sine 0.70) opens the side when its rim leaves a gap of more than 35 degrees round the hole; with no such gap it is the end, and MACH-HOLE-SLANTED reports it. The two rules ask the same function, so a flat face is in one finding only. A steep end that leaves too little wall for MACH-HOLE-SLANTED to see a hole is reported here, so that it is not lost.

**Why.** The book gives the guideline without numbers; the limits are our own and are named in `hole_cross.rs`, `hole_open.rs` (called `hole_side.rs` before the merge with main, where MACH-HOLE-EDGE took that name) and `docs/machinability.md`.

**Dropped.** The test "the axis is inside the other hole" for the bad case: it calls every pair of crossing axes bad, against the issue's example. A finding for a keyway or a slit: it is cut after the hole.

**Cost to change.** The limits are constants in `hole_cross.rs` and `hole_open.rs`. Reading the pages: one flag in `rules.json`, one row in the docs and the list in `tests/sources.rs`.
