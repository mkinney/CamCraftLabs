---
issue: 1218
summary: "mold air: a pocket narrower than two grid steps, measured between its walls, says in its own finding that its volume is not reliable; every high point keeps its crowns, and a dense flat top takes seconds; the note of small high points may still depend on the mesh"
---

## CamCraftLabs#1218 - thin ribs, dense flat tops, and the note of small high points

**Decided.** Three things, one per limit of CamCraftLabs#1218.

1. A pocket that the grid cannot measure says so in its own finding (`air.thin`). In the JSON it has
   `width_mm` and `grid_limited: true`; a wider pocket has `null` and `false`. The width is measured
   between the walls (`air_width`): at each column of the pocket, half way up its air, the shortest
   level line from wall to wall. The pocket's width is the one that half of its air stands under,
   and the limit is two grid steps, because a width on the grid is good to one step only.
2. Every high point keeps its crowns. A crown now looks only at the triangles in its reach, and
   between its floor and its top. The others could not change its answer, so the pockets, volumes
   and notes stay the same, and only the time falls.
3. The note of small high points may depend on the mesh. The pockets and their volumes do not
   (CamCraftLabs#961). The note counts high points that fall between the grid lines, and whether one
   of them is a note, a pocket or neither turns on the joins of its crowns, which stand where the
   mesh has its triangles.

**Why.** The audit of #1218 measured a rib of 0.5 to 1.5 grid steps reading from almost nothing to
nearly twice its volume, a flat top of 158,400 triangles taking 25.7 s, and a note that counted 2
high points on one mesh of a box and 1 on another.

**Dropped.**
- No crowns for a plateau whose convex hull is at least four steps wide. The hull of a thin frame or
  of an L is wide while each arm can stand between the grid lines, so their air was lost with no
  pocket and no note (found in the review of the pull request #1259).
- The width from the roof faces: a narrow face on a wide pocket, or a face that is only divided,
  made the pocket look narrow. The width from the volume on the grid: it is the number in doubt.
- A finer grid where the part is thin, or a volume built from the faces: each would change every
  volume of the check, and the issue accepts the finding that says so.
- A note that does not depend on the mesh: it needs that same finer measure.

**Limits.** A pocket that is part thin rib and part wide room is marked only when at least half of
its air is in the thin part. The time still grows with how dense the mesh is on each grid step.

**Cost to change.** The width is in `air_width.rs` alone, and the search of a crown in
`air_crowns::crown`. A finer measure would replace the first, and the two fields with it.
