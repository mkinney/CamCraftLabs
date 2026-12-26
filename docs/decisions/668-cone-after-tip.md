---
issue: 668
summary: "The STEP reader works out the exact (u, v) of a point of a cone when the point search and the tip both miss it; the tip is tried first, and the limit for a point off its surface stays 0.1 mm"
---

## CamCraftLabs#668 - the STEP reader finds the point after the tip of a cone

**Decided.** When the point search finds no (u, v) for a boundary point of a cone, the reader tries the tip (`chart.rs`, `apex`, see [668-cone-tip.md](668-cone-tip.md)) and after it the lines of the cone (`on_cone`): u is the angle round the axis, v comes from the height over the tip. Both are for cones only, and a result counts only when the boundary point is within the same 0.1 mm of it.

**Why.** A SolidCraft file with blind drilled holes was still refused (mkinney/nc2sc#140): "face 19 (cone): a boundary point is not on its surface". A cone cut in SolidCraft has its placement at its tip, with radius 0. The tip is then found, but the search for the next point starts from the tip, where the surface has no derivative along u, and finds nothing. The coarse search covers v from 0 to 1 only, and that point is at v = 1.502.

**Why the tip comes first.** A tip vertex that is rounded in the file, by 0.000001 mm or more, has an exact (u, v) beside the tip. The loop then passes no pole, and the face is refused ("a closed band without a seam edge") or gets a wrong volume without a message. `apex` gives such a point the (u, v) of the tip itself.

**Can still pass a bad program.** `on_cone` is asked only where the reader gave an error before, so no file that was read changes. Files that were refused are now read:
- A point farther than 0.1 mm from the cone is still an error (`tests/cone_tip.rs`, `tests/cone_after_tip.rs` and `src/chart_tests.rs`, with 0.5 mm).
- The surface of ISO 10303-42 goes on past the tip, and the formula follows it there: a file whose face crosses the tip is no longer sure to be refused for that reason.
- A tip vertex up to 0.1 mm off the tip of the surface is read as the tip, as before. For a cone placed at its tip only some of these were read before; now most are. A review found two generated files with the tip 0.05 mm off that main refuses and that now get a volume of 0.908 of the exact one.

**Checked.**
- The 411 STEP files of this repository give the same facts before and after, byte for byte, with the default mesh and with 0.02 and 0.005 mm. This alone does not show much: only 22 of them have a cone, and none has a rounded tip.
- So: 45,360 reads of generated drill points with rounded points or a moved tip. Each of the 19,550 that main reads is read with the same volume, and 6,650 more are read. With a mesh of 0.005 mm the volumes of these are 0.995 to 1.003 of the exact ones, as for those that main reads; with the default mesh 0.941 to 1.030 (main: 0.929 to 1.042).
- Plates from SolidCraft with 90 and 118 degree points, three sizes, countersinks and a sloped face (`tests/drill_plates.rs`).

**Still refused.** A rounded tip that the point search finds beside the tip, mostly on a cone at an angle: an error, as before.

**Dropped.**
- `on_cone` in the place of `apex`: it loses files with a rounded tip.
- An exact (u, v) map as the first try for each cone: it changes the mesh of files that are read today (see 668-cone-tip.md).
- A wider limit, or a coarse search over a larger range of v: the first accepts broken files, the second still depends on the size of the cone.

**Cost to change.** One function. nc2sc reads STEP through this crate at a pinned commit, so it needs a new pin.
