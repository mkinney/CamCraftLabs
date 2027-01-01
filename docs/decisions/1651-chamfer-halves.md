---
issue: 1651
summary: "MACH-EDGE-CHAMFER: the two halves of one cone are one finding, on the halves that a tool reaches; two countersinks on one axis stay two"
---

## CamCraftLabs#1651 - a chamfer or countersink in two half cones is counted once

**Decided.** In `chamfers::check` (`crates/machinability/src/chamfers.rs`), the chamfer faces
of one cone that a seam splits are one group before the cut is judged: the faces of a cone chamfer
that share an edge the surface runs smooth over (`edgegeo::same_cone`, moved from `hole_cross.rs`
where CamCraftLabs#1637 wrote it). `halves` groups the chamfers of `edgegeo::chamfers` with a
union-find over those seams. Two countersinks on one axis, one at each end of a hole, share no seam
and stay two findings.

**Access is judged for each half.** The seam proves one surface, not equal access: a cover can lie
over one half alone. The finding (or the tool line of a stock angle) stays when the tool reaches any
half. It marks exactly the halves that it reaches, its length is the sum of theirs, and it lies at
their middle. When the tool reaches none there is no finding, as for a whole cone. The order of the
faces in the file does not change the result.

**Why.** Many CAD programs write a cone as two halves; MACH-EDGE-CHAMFER then counted one
chamfer or countersink twice, and the two cost more points than the whole. The part of our own in
the issue (a D10 through hole with a 77 degree countersink to D16) read once at 40.8 mm with whole
faces and twice at 20.4 mm in halves. The seam test is the reader's: the exact normals of the two
faces agree along a seam (CamCraftLabs#1081), and a file without edge normals takes the straight
generatrix. The tests are `chamfers_halves_tests.rs` (the grouping) and, in
`crates/machinability-web/tests`, `chamfer_halves.rs` (the part in one face and in two) and
`chamfer_cover.rs` (a cover over one half, in both orders, and over both).

**With cones.rs (CamCraftLabs#1619).** The angle of each half and the question whether it lies in a
hole come from `cones::tilt_cos` and `cones::in_hole`. The halves of the end of a blind hole are
joined there by their common tip (`cones::ends`). A chamfer has no tip, so that rule cannot group
it, and the seam stays the rule here.

**Dropped.** Merging inside `edgegeo::chamfers`: its `Chamfer` has one face, and
`small_setup::only_chamfers` asks per face, so the merge belongs where a finding is made.
Grouping by the cone's axis and radius instead of the seam: two countersinks on one axis at the
two ends of a hole share axis and radii and must stay two; the seam tells the split from the
pair. Reading the seam from the mesh: the exact normals are there for every file both readers
write today, as in CamCraftLabs#1637.

**Cost to change.** The grouping is local to `halves` and its seam test to `edgegeo::same_cone`.
A cone split along a curve that is neither straight nor carries the normals would need a mesh
fallback in `same_cone`, which both checks would then share.
