---
issue: 1660
summary: "The wall over the step of a counterbore under a face that is not square to the hole is told once, by the least wall beside the hole: the MACH-THIN-WALL finding over that floor or step is left to it"
---

<!-- provenance: decision record for CamCraftLabs#1660; our own text. -->
## CamCraftLabs#1660 - The wall over a step under a face that is not square to the hole

**Decided.** When the least wall beside a hole (MACH-HOLE-EDGE) is measured from a part of the hole
that ends at a flat floor or a step, and a finding of MACH-THIN-WALL tells that same floor or step
together with the face the wall is measured to, the MACH-THIN-WALL finding is left out of the report
and the hole's wall tells the place with the least value. Only a finding of the thin kind is left
out; one that says how tall a wall is stays, as a tall tube wall does (CamCraftLabs#1618). With a
face square to the hole nothing changes: the part of the hole is still left to MACH-THIN-WALL by
`told_as_floor` in `hole_mouth.rs`.

**Why.** An upright D6 bore from below ends in a flat step a little under a top that slopes, and a
D4 bore goes on through that top. The true least wall, from the rim of the D6 on the low side,
square to the top, is 0.30 mm. MACH-THIN-WALL takes the middle thickness over the step: it tells
0.46 mm at 3 degrees, 0.96 mm at 12, and nothing at 25, where the middle is over the limit. Since
CamCraftLabs#1626 MACH-HOLE-EDGE tells the same material too, with the right 0.30, so one thin place
took points twice, with two numbers. The least wall beside a hole is by construction no more than
the middle thickness over the floor or step it is measured from, so the hole's number is the one to
keep, and the other finding is the duplicate.

**Dropped.** Letting `told_as_floor` take faces that are not square to the hole and leaving the part
to MACH-THIN-WALL: that would keep the larger middle number (0.46) and drop the true least wall
(0.30), the opposite of what the issue asks. Comparing the two numbers before choosing one: the
least wall beside a hole cannot be more than the middle thickness over the step it is measured
from, so there is nothing to compare, and a tall-wall finding has no such number to compare with.
Leaving the dedup to the report or the plugin: the two findings come from one analysis, and the
score and the fix advice read the finding list, so the place is told once where it is found.

**Cost to change.** Another rule that tells the same material over a hole's floor or step would
need its own way of being left to the hole's wall. The link from a wall to the part of the hole it
is measured from (`Wall::part`) is what a later rule can use too.
