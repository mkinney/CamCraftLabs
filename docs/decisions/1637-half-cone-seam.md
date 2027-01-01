---
issue: 1637
summary: "MACH-HOLE-CROSS: the two halves of one cone are no ends of a hole; a seam is read from the exact normals of the edge between them"
---

## CamCraftLabs#1637 - a countersink in two half cones is no curved end of the hole

**Decided.** A hole that ends on a countersink cone written as two half cones gets no
MACH-HOLE-CROSS. In `curved_ends` (`crates/machinability/src/hole_cross.rs`), a neighbour
behind the cone is skipped when it is another face of the same cone (`same_cone`): two faces
are of one cone when they share an edge the surface runs smooth over, which the reader's exact
normals of the two faces show when they agree (cosine above 1 - 1e-6); a file whose edges carry
no normals takes a straight edge between two cone faces as such a seam, the generatrix of a cone.
A face of another surface behind the cone keeps the check, so a countersunk hole on a round shaft
keeps its finding.

**Why.** The issue rated 45 public STEP parts of a robot arm and a router at main 6d5d8a766: of
the 43 it could read, 14 findings were of this kind. A plain countersunk hole square to a flat
face was called a curved end because STEP files often write the cone as two halves: behind one
half the check found the other, and the edge between the two runs up the cone, so its rim rises
and falls by more than a hundredth of the diameter. The four unit tests of the repair were red
before it and green after; the STEP test of the reader path
(`crates/machinability-web/tests/split_cone.rs`) names the finding with the skip removed and is
silent with it. Both readers give the exact normals of an edge (CamCraftLabs#1081): at a seam
they are the normals of one surface, at a step between two cones they differ by the crease.

**Dropped.** Grouping the faces of a cone into one group before the check, as `cyl::groups` does
for cylinders: more machinery than the scan needs, which only asks which neighbours to skip.
Skipping every cone neighbour of a cone: it would lose a real end, a hole that ends on a second
cone or on a ball behind a countersink; the seam test keeps those (the ball and shaft tests pin
the scan). Reading the seam from the mesh, the facet normals across the edge: the exact normals
are there for every file both readers write today, and the mesh would serve no file the readers
make. Changing the readers to write a cone as one face: the split is how the world writes it, and
the check must read the files as they are.

**Cost to change.** The tolerance of the normals and the straight-edge fallback are local to
`same_cone`. A file that splits a cone along a curve that is neither straight nor carries the
normals would need the mesh fallback added there. A cone group (CamCraftLabs#1651 counts a split
chamfer or countersink twice in MACH-EDGE-CHAMFER) could use the same test.
