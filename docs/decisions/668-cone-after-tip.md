---
issue: 668
summary: "The STEP reader works out the exact (u, v) of any point of a cone, not only of its tip, when the point search finds nothing; the limit for a point off its surface stays 0.1 mm"
---

## CamCraftLabs#668 - the STEP reader finds the point after the tip of a cone

**Decided.** When the point search finds no (u, v) for a boundary point of a cone, the reader works it out from the lines of the cone (`chart.rs`, `on_cone`): u is the angle round the axis, v comes from the height over the tip. This takes the place of `apex` of [668-cone-tip.md](668-cone-tip.md), which gave the tip only. It is still the last try, for cones only, and the result counts only when the boundary point is within the same 0.1 mm of it.

**Why.** A SolidCraft file with blind drilled holes was still refused (mkinney/nc2sc#140): "face 19 (cone): a boundary point is not on its surface". SolidCraft can put the placement of a cone at its tip, with radius 0. The tip is then found, but the search for the next point starts from the tip, where the surface has no derivative along u, and finds nothing. The coarse search covers v from 0 to 1 only, and that point is at v = 1.502.

**Can still pass a bad program.** A point farther than 0.1 mm from the cone is still an error (`tests/cone_tip.rs`, `src/chart_tests.rs`). The formula also takes points on the other side of the tip, because the surface of ISO 10303-42 goes on there: a file whose face crosses the tip is no longer sure to be refused for that reason.

**Checked.** The 410 STEP files of this repository give the same answer before and after, for machinability (from the top, and from six sides) and for mold (injection, rotational, rubber). With a mesh of 0.02 mm one file differs: `14-hole-drilled.step` of make-parametric-plugin has the same points and volume, but some triangles of its cone join them in another way. The last digits of the tip's (u, v) are not the same as before.

**Dropped.**
- An exact (u, v) map as the first try for each cone: it changes the mesh of files that are read today (see 668-cone-tip.md).
- A wider limit, or a coarse search over a larger range of v: the first accepts broken files, the second still depends on the size of the cone.

**Cost to change.** One function. nc2sc reads STEP through this crate at a pinned commit, so it needs a new pin.
