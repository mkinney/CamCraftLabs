---
issue: 1321
summary: "check-part refuses a freeform part whose edge ends are not corners of SolidCraft's mesh (a moved component), and a coarse mesh may cover down to half of a small face"
---

## CamCraftLabs#1321 - When check-part trusts SolidCraft's mesh

**Decided.** Two changes in how `direct.rs` fits the mesh to the listed faces.
- When a body has a freeform face, both ends of every listed edge must be corners of the mesh,
  within 0.05 mm. Otherwise the part is refused (`checked: false`).
- When the mesh was asked for with a chord coarser than the usual 0.1 mm and no cut fits with each
  face's area within 25 %, the cut is tried again with 4 times the chord squared more (0.64 mm² at
  0.4 mm), up to 50 % of a face. This try sums the square roots of the differences, so that one short
  rounding counts less than a rounding that took a triangle of the face before it.

**Why.** `model.mesh` is in the coordinates of the component, `model.faces` and `model.edges` are in
those of the design. The surfaces show a move, except a freeform one, which takes a triangle at any
place: a bottle moved along its flat faces was checked 100 mm away from where it is. The ends of the
edges are exact points of the part that a mesh keeps, so the test does not depend on the chord. The
fluted cup was refused because its mesh, asked for with 0.4 mm, covers less than 75 % of a small
rounding. The limits are our own choice, not values from a source.

A part that was checked before is cut the same way, because the
larger limit comes only after a refusal.

**Dropped.** 50 % for every face: a large freeform face then took triangles of the freeform face
beside it, and the part was read with wrong faces. Moving the mesh into the design: the reply names the component but not where it
is, and a refusal is safe. The middle of each edge near a side that two faces share: the tolerance
would follow the chord (over 1 mm for a coarse mesh), and a seam has no such side. A finer mesh
after a refusal: it costs fuel and a host call, and a run out of fuel ends the caller's run.

**Cost to change.** Contained in `direct::cut` and `in_place.rs`. The tests are
`tests/check_part_mesh.rs` and the package cases `check-part-bottle*.json` and `check-part-cup.json`.
