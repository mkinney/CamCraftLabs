---
issue: 1641
summary: "MACH-HOLE-FLAT-BOTTOM counts a flat face as the floor of a hole only when the face closes the hole: the axis of the hole passes through it, or the whole face lies inside the wall; a through hole with a counterbore keeps no finding at any counterbore size, and a blind hole with a flat bottom keeps its finding"
---

## CamCraftLabs#1641 - A floor is read only where the hole ends

**Decided.** In `ends` (`crates/machinability/src/holes.rs`), a flat face at the hole wall counts
as the floor of MACH-HOLE-FLAT-BOTTOM only when it closes the hole: the axis of the hole passes
through the region of the face (read from the face's own triangles), or the whole face lies inside
the wall of the hole (every vertex within the radius plus the slack the rest of the hole checks
use). The area comparison (within 8 % of the disc of the hole) stays.

**Why.** `ends` took any plane face square to the hole, at any place along it, whose area was
within 8 % of the hole's disc. The counterbore floor of a through hole is such a ring when the
counterbore is small: below the D14 counterbore of the issue, the ring is 75.4 mm2 against the
78.5 mm2 of the D10 hole, so the through hole was told "blind hole with a flat bottom". The ring
lies beside the wall, and the hole passes through it: it closes nothing. A face that closes an end
either covers the axis (a floor) or lies wholly inside the wall (a floor with only a small hole
through it, which still closes the counterbore). The three cases of the issue are the tests: the
through hole with a D14 and a D18 counterbore gets no finding, the blind hole with a flat bottom
keeps its finding, and a D14 counterbore over a D3.5 hole keeps its finding, the ring being inside
the counterbore's wall.

**Dropped.** An axial-position test only (the face must lie at an end of the hole wall): the ring
of a counterbore lies exactly at the end of the hole wall below it, so position alone does not
tell the ring from a floor. A point-in-face test on the global mesh instead of the face's own
triangles: the face carries its own triangles, and the test stays a function of the face and the
hole. Reading the floor from `ends_open` (the through check) instead: that check reads the edges
at the two ends of the wall and asks which way each face points; it says the ends of the issue's
hole are open, which is right, and gives no floor face to compare areas with.

**Cost to change.** A face with no triangles (an older reader, a hand-built test part) can only
close the hole by the inside-the-wall clause; a floor that reaches past the wall of its hole would
then need the triangles back. The 8 % area rule is untouched, so a floor of a much different area
is still not read.
