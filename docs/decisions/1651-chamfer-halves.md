---
issue: 1651
summary: "MACH-EDGE-CHAMFER: the two halves of one cone are one finding of the whole length, both faces marked; two countersinks on one axis stay two"
---

## CamCraftLabs#1651 - a chamfer or countersink in two half cones is counted once

**Decided.** In `chamfers::check` (`crates/machinability/src/chamfers.rs`), the chamfer faces
of one cone that a seam splits are merged into a single finding before the cut is judged: the
faces of a cone chamfer that share an edge the surface runs smooth over (`edgegeo::same_cone`,
moved from `hole_cross.rs` where CamCraftLabs#1637 wrote it) are one chamfer, with the whole
length of the cone (the sum of the faces' lengths) and both faces marked, the finding placed at
the middle of its faces. The test `halves` groups the chamfers of `edgegeo::chamfers` with a
union-find over those seams; everything after it (the tool angle, the odd-angle finding, the
MACH-ODD-ANGLE skip) sees one chamfer. Two countersinks on one axis, one at each end of a hole,
share no seam and stay two findings.

**Why.** Many CAD programs write a cone as two halves; MACH-EDGE-CHAMFER then counted one
chamfer or countersink twice and each half cost more points than the whole (the issue's part of
our own: a round block D40, 12 mm high, a D10 through hole and a 77 degree countersink to D16,
read once at 41.0 mm long with whole faces and twice at 20.5 mm each in halves). The seam test
is the reader's: the exact normals of the two faces agree along a seam (CamCraftLabs#1081), and
a file without edge normals takes the straight generatrix. The unit tests of `halves` pin the
merge, the step between two cones, the two ends of one hole, and a cone beside a plane; the STEP
test `crates/machinability-web/tests/chamfer_halves.rs` compares the issue's part with the cone
in one face and in two (one finding, the same 41.0 mm length, both faces marked, no other
finding differing) and a hole with a countersink at each end (two findings).

**Dropped.** Merging inside `edgegeo::chamfers`: its `Chamfer` has one face, and
`small_setup::only_chamfers` asks per face, so the merge belongs where a finding is made.
Grouping by the cone's axis and radius instead of the seam: two countersinks on one axis at the
two ends of a hole share axis and radii and must stay two; the seam tells the split from the
pair. Reading the seam from the mesh: the exact normals are there for every file both readers
write today, as in CamCraftLabs#1637.

**Cost to change.** The grouping is local to `halves` and its seam test to `edgegeo::same_cone`.
A cone split along a curve that is neither straight nor carries the normals would need a mesh
fallback in `same_cone`, which both checks would then share.
