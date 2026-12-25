---
issue: 1253
summary: "The width of a pocket or slot is measured across the pocket's own walls, not along the axes of the file; the refinement follows a wall normal only when the wall is a plane, so round floors keep the axis chord"
---

## CamCraftLabs#1253 - A pocket width measured across the pocket's own walls

**Decided.** `walls::across` still starts from the two axes square to the floor, but when the
wall a ray hits is a `"plane"` face it re-measures along the direction of that wall's normal
projected square to the floor: the width of a pocket is the span across the pocket's own walls,
not along a line square to the axes of the file. Curved walls keep the measure along the axis.
Both callers follow: `pocket_floors` and `slotfix::widen`.

**Why.** The fault the issue names: a pocket or slot turned in its plate looked wider than it is
and a narrow one could be missed, because MACH-DEEP-NARROW, MACH-SLOT-DEPTH and MACH-SMALL-FEATURE
use the width. The tests in `crates/machinability/tests/turned_pockets.rs` pin it: a 22 x 22 x 9
pocket turned 0, 20, 30 and 45 degrees reads 22.0 mm at every turn (the old code read 19.3 at 20
degrees, and a 30 x 3 x 14 slot lost MACH-DEEP-NARROW at 45 degrees, where the width read 4.2).
Refining only on plane walls is what keeps every stored part's answer: of the 181 stored
`data/**/*.brep.json` files, 163 analyse byte-identically and the other 18 differ only in which
wall face a mark names (same rules, severity, words, measures, limits, score and verdict). The
first version refined along every wall normal and changed three answers on round floors
(`thick-permanent.halves` 10.75 to 18.75, `thick-zamak.halves` 4.5 to 12.5,
`pin_blind_counterbore` 79.6 to 80.0): across a curved wall the re-cast line misses the centre
of the cylinder and overestimates the chord, while the chord at the probe along the axis is the
exact local width of a round floor. Plane-only avoids that regression.

**Dropped.** Deriving a part frame from the pocket walls instead of per-probe refinement: that
is CamCraftLabs#1217's ground and moves more than the width. A diameter for round floors: the
axis chord at the probe already is the local chord, so a cylinder-axis fit would add machinery
for no number. Taking `min(refined, axis)` for plane walls: the refined span is the pocket's own
width, and keeping the axis span beside it could only bring back the slanted line the issue
removes.

**Cost to change.** Contained in `walls::across` and its two callers; a later change to round
floors would extend the refinement to cylindrical faces with their axes. The invariants are the
three tests in `crates/machinability/tests/turned_pockets.rs`, which fail on the old code.
