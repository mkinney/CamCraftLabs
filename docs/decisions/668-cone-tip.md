---
issue: 668
summary: "The STEP reader works out the tip of a cone from its straight lines when the point search finds nothing there; the limit for a point off its surface stays 0.1 mm"
---

## CamCraftLabs#668 - the STEP reader finds the tip of a cone

**Decided.** When the point search finds no (u, v) for a boundary point of a cone, the reader tries the tip of the cone, worked out from two opposite straight lines of the cone (`chart.rs`, `apex`). The tip counts only when the boundary point is within the same 0.1 mm of it as for each other point.

**Why.** nc2sc refused a whole SolidCraft model for one drill point (mkinney/nc2sc#47): "face 110 (cone): a boundary point is not on its surface". The point was on the surface to within rounding: it was the tip. The search fails there for two reasons:
- the surface has no derivative along u at the tip;
- SolidCraft puts the placement of the cone at its wide end, so the tip is far outside the range of v that the coarse search covers (v = -2.98 for a range of 0 to 1).

With the fix, the test part's program compares with its model: at most 0.003 mm over-cut.

**Can still pass a bad program.** Nothing new: the tip is tried last, only for a file that was refused before, and a point farther than 0.1 mm from the tip is still an error. `tests/cone_tip.rs` has both cases.

**Dropped.**
- A wider limit for a point off its surface, or the file's own uncertainty: the point was not off the surface, and a wider limit accepts broken files.
- An exact (u, v) map for each cone, as for planes and cylinders: it changes the mesh of files that are read today, and the pages and plugins have pinned results on them.

**Cost to change.** One function.
