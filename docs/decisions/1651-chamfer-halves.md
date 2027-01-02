---
issue: 1651
summary: "MACH-EDGE-CHAMFER: the faces of one cone that the check finds as chamfers are one finding with their size together, on those that a tool reaches; a narrow ring can be missed (#1735); two countersinks on one axis stay two"
---

## CamCraftLabs#1651 - a chamfer or countersink in two half cones is counted once

**Decided.** One rule: faces are one finding only when they lie on the same cone, so one axis line,
one tip and one angle. `cone_parts::groups` is the one place where faces get together. It joins
chamfer faces over their seams, and `one_cone` must hold for all of them: one cone goes through the
corners of their meshes, within the 0.01 mm of that file; the ends and the middle of each of their
edges lie on it; and the exact normals there are those of the cone, within `cones::ANGLE_TOL`. Each
other face is judged alone. `edgegeo::chamfers` finds the chamfer faces one by one, so a group can
only replace findings of its own faces. Two countersinks on one axis, one at each end of a hole,
share no seam and stay two findings.

**A seam alone is no proof.** Two cones can touch along a straight edge and have the same normals
there: included angles of 77 and 103 degrees, open to +Z and to -X, or two rounds of a tapered
pocket. They are two findings, in any order of the faces and of the setups.

**No finding is lost.** A face that the one finding of its cone does not mark is judged alone, and it
keeps the finding that it has alone, if any.

**Access is judged for each half.** The seam proves one surface, not equal access: a cover can lie
over one half alone. The finding (or the tool line of a stock angle) stays when the tool reaches any
half. It marks exactly the halves that it reaches, its size is that of those halves together, and it
lies at their middle. When the tool reaches none there is no finding, as for a whole cone. The order of the
faces in the file does not change the result.

**The size comes from the joined faces, never from a sum over them.** A cone can be split along it,
around it, or both, so no face can be taken to span the slant or the turn. `cone_parts::size` fits
one cone to the corners of all the faces. The width is the slant from the smallest to the largest
radius that they cover. The length is the mean over that slant of the arc that they cover at one
height, which for one face is its area over its width, as before. For the same surface covered, the
number of the faces, their order and the place of the seams do not change it.

**The limit: only faces that the check finds as chamfers count.** The size is that of those faces,
not always that of the whole cone. `cones::leans` does not see every narrow ring as a cone, as on
`main` before this change, so a cone in rings or halves can be found in part, with the size of that
part, or not at all. Where the seams lie can decide that. CamCraftLabs#1735 has the cases and is
open.

**When the size is not sure, each face is judged alone**, as before this change: they cover a place twice, or a height
between their ends has none of them (a cover hides the middle one of three rings). So is each ring
of a cone that is wider than the widest chamfer tool: no one finding can stand for them. A single
face keeps its own width and length.

**Why.** Many CAD programs write a cone as two halves; MACH-EDGE-CHAMFER then counted one
chamfer or countersink twice, and the two cost more points than the whole. The part of our own in
the issue (a D10 through hole with a 77 degree countersink to D16) read once at 40.8 mm with whole
faces and twice at 20.4 mm in halves. The seam test (`edgegeo::smooth`, from CamCraftLabs#1637) is the reader's: the exact normals of the two
faces agree along a seam (CamCraftLabs#1081), and a file without edge normals takes the straight
generatrix. The tests are `cone_parts_tests.rs` (the grouping and the size),
`crates/machinability/tests/chamfer_cones.rs` (cones that touch, and 2,000 random groups of cones
against each face alone) and, in `crates/machinability-web/tests`, `chamfer_halves.rs` (the part in one face and in two),
`chamfer_parts.rs` (rings, halves, both, a missing quarter) and `chamfer_cover.rs` (a cover over one half, in both orders, and over both).

**With cones.rs (CamCraftLabs#1619).** The angle of each half and the question whether it lies in a
hole come from `cones::tilt_cos` and `cones::in_hole`. The parts of a cone in a
hole are joined there about the axis of the hole (`Holes::whole`). A chamfer on the outside has no
hole, so that rule cannot group it, and the seam stays the rule here.

**Dropped.** Merging inside `edgegeo::chamfers`: its `Chamfer` has one face, and
`small_setup::only_chamfers` asks per face, so the merge belongs where a finding is made.
Grouping by the cone's axis and radius instead of the seam: two countersinks on one axis at the
two ends of a hole share axis and radii and must stay two; the seam tells the split from the
pair. Reading the seam from the mesh: the exact normals are there for every file both readers
write today, as in CamCraftLabs#1637.

**Cost to change.** The grouping and the size are local to `cone_parts.rs`, the seam test to
`edgegeo::smooth`.
A cone split along a curve that is neither straight nor carries the normals would need a mesh
fallback in `same_cone`, which both checks would then share.
