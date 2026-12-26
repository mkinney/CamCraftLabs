---
issue: 1321
summary: "check-part refuses a part in a moved or turned component (component.list) and a freeform part whose edge ends are not corners of SolidCraft's mesh, and a coarse mesh may cover down to half of a small face"
---

## CamCraftLabs#1321 - When check-part trusts SolidCraft's mesh

**Decided.** Four rules on when `check-part` trusts the mesh.
- When a body, of any surfaces, is not in the design itself, SolidCraft is asked for the placements
  (`component.list`, read-only, a new command in the manifest). When the body's component, or one
  that holds it, has a placement that is not the identity or a move that is not captured yet, the
  part is refused (`checked: false`). So is one whose component the list does not place.
- Of a component placed more than once, the first placement counts for a body under its own name, at
  each level: SolidCraft gives that name to the body at the first placement (its source, `placed_name`
  in `crates/doc/src/assembly.rs`, and measured in the third review of CamCraftLabs#1370). A copy has
  a name such as `Block (Part:2)`. SolidCraft 0.60.2 has no mesh for that name (`model.mesh`: unknown
  body), which ends the caller's run, as in 0.3.9. For a version that gives one, a copy is refused
  when one of the placements is moved, because the list does not say which placement a copy is.
- When a body has a freeform face, both ends of every listed edge must be corners of the mesh,
  within 0.05 mm. Otherwise the part is refused too.
- When the mesh was asked for with a chord coarser than the usual 0.1 mm and no cut fits with each
  face's area within 25 %, the cut is tried again with 4 times the chord squared more (0.64 mm² at
  0.4 mm), up to 50 % of a face. This try sums the square roots of the differences, so that one short
  rounding counts less than a rounding that took a triangle of the face before it.

**Why.** `model.mesh` is in the coordinates of the component, `model.faces` and `model.edges` are in
those of the design. The surfaces do not show every move. A freeform one takes a triangle at any
place: a bottle moved along its flat faces was checked 100 mm away from where it is. Cylinders and
flat faces show a shift, but not each turn: a half pipe turned over about its axis lies on the same
surfaces again and was checked on the wrong side. The placement is exact and shows each move and
turn. The ends of the edges are exact points of the part that a mesh keeps, so that test does not
depend on the chord; it is a second look that needs no placement. Alone it is not enough: a turn
about the axis of a bottle can bring the ends to other corners of the same rims. Both turns were
measured in the reviews of CamCraftLabs#1370.

The fluted cup was refused because its mesh, asked for with 0.4 mm, covers less than 75 % of a small
rounding. The limits are our own choice, not values from a source.

A part that was checked before is cut the same way, because the larger limit comes only after a
refusal.

**Accepted.** A part that a turn brings onto itself, such as a full round post, is refused too when
its component is turned, although it could be checked. The caller gets a refusal, not a wrong place.

**Dropped.** Refusing a part when any placement of its component is moved: a copy is nearly always at
another place, so every part that is used twice was refused. Reading the placement out of a copy's
name: SolidCraft changes the form of the name when it is not unique. Asking for the placement only for
a part with a freeform face: the half pipe above.
50 % for every face: a large freeform face then took triangles of the freeform face beside it, and
the part was read with wrong faces. Moving the mesh into the design with the placement: a component
can have more than one, and a refusal is safe. The centroid and the point that
`model.faces` gives of each face, against its triangles: the limit would follow the chord, and a
shape with a mirror plane can be turned so that both still fit. The middle of each edge near a side
that two faces share: the tolerance would follow the chord (over 1 mm for a coarse mesh), and a seam
has no such side. A finer mesh after a refusal: it costs fuel and a host call, and a run out of fuel
ends the caller's run.

**Cost to change.** Contained in `direct::cut`, `in_place.rs` and `component/part.rs`. The tests are
`tests/check_part_mesh.rs` and the package cases `check-part-bottle*.json`,
`check-part-half-pipe*.json` and `check-part-cup.json`.
