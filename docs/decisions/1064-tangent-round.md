---
issue: 1064
summary: "A rounded end tangent to an outside cylinder no longer holds it when the surface at the ray does not lean against the way out and no point of that face stands out past the cylinder's true radius; an edge is sharp only when the true surfaces at the edge, read from the mesh points and not from the triangles, differ by more than 1.1 degrees; ROTO-CORNER measures a torus or freeform rounding across its edge the same way"
---

## CamCraftLabs#1064 - a cylinder with tangent rounded ends gets a false strippable undercut and a false sharp corner

**Decided.** Two changes to how the mold check reads the mesh, and one new measure. No tolerance
on a distance or an angle is added.

1. The undercut ray (`release::Release`, of CamCraftLabs#971). A triangle of another face that
   faces against the way out still holds the sample, with one exception
   (`Release::tangent_noise`), for a sample of an outside cylinder along the way out. Both must
   be true:
   - the surface through the triangle's corners does not lean against the way out (the test that
     CamCraftLabs#971 uses for a sample's own face), and
   - no point of that face lies further from the cylinder's axis than its true radius.

   The ray itself stays where it was. A hole is left as it was.
2. Sharp edges (`sharp::is_sharp`, moved out of `topo.rs`). The points of the mesh lie on the true
   surface; its triangles do not. The points next to the edge are turned round the edge's own
   circle (or moved along its line) into one plane. The circle through the edge and two of them
   gives the direction of the surface at the edge. An edge is sharp when the triangles differ by
   more than 1.1 degrees, as before, and these true directions do too. So this can only take edges
   out.
3. ROTO-CORNER (`rotational_part::corners`) measures a tangent edge of a torus or freeform rounding:
   the radius of that same circle (`sharp::radius_across`).

**Why.** Both false findings of the issue come from the mesh, not the part:

- At the rim of the float's rounded end, a triangle has two corners on the 25 mm circle and one
  just inside it (24.972 mm). The chord between the two is at 24.951 mm, so this triangle leans
  0.8 degrees against the pull, over the chord of the wall. The surface there does not.
- The triangles next to a round edge lean by the width of their row and by the chords of the edge,
  2 to 4 degrees on the float. The two parts mix, so no allowance on the triangles' normals is
  both wide enough for the float and narrow enough for a 5 degree crease.

The circle is exact for a rounding of constant radius along a line or a circle, whatever the widths
of its rows are, and for a cone at its rim: the float's ends read 18.0 mm, the medallion's
roundings 1.0 and 0.8 mm, the grommet's 1.0 mm.

The third change keeps right findings: the medallion's centre rounding (R1, under the 4.76 mm of
ROTO-CORNER) and the fluted cup's roundings were reported only because their edges read as
sharp ("corner radius 0.00 mm"). They are now reported with their radius.

**Compared.** Main (with CamCraftLabs#971) against this change, on every stored part (177 parts in
`data/mold` and `data/machinability`) under 8 settings each (pull along +Z, -Z, +X, -X, +Y, -Y,
rotational HDPE, sand-cast A356) and four examples of CamCraftLabs#970 with their own settings:
1420 checks. Main gives 17459 finding lines, this change 16856. 654 lines go, and 51 are new:

- 595 MOLD-CORNER on the five copies of the fluted cup (119 each): "sharp inside edges" between the
  rounded rim and the flutes. Each is the tangent edge of a rounding.
- 28 MOLD-CORNER on the four rubber rings: 4 sharp inside edges become 2. The two that go are the
  straight seams where the file splits one cone in two halves (true angle 0.03 degrees).
- 8 CAST-JUNCTION on the same rings: a hot spot at the same two seams, where no walls meet.
- 2 MOLD-CORNER on the keychain: 277 become 272, and 32 become 28. The 9 edges join two curves of a
  letter outline (true angle 1.11 degrees or less).
- The float: 3 MOLD-STRIP and 2 ROTO-CORNER (the issue), and 2 MOLD-UNDERCUT that come back without
  the straight cylinder F2.
- 14 ROTO-CORNER that come back with another middle, or with their radius in place of 0.00 mm.

The 51 new lines are 46 of these findings in their new form, and the float's draft findings
(MOLD-DRAFT 4, CAST-DRAFT-SAND 1): its straight cylinder has no draft, and a held face gets no draft
finding, so the false undercut hid them. `expected.json` now names MOLD-DRAFT 1 for the float's own
check, the same rule that the rotational check of a square box gets
(`the_passing_box_raises_no_rotational_rule`).

Edge by edge: of all edges of the 177 parts, 738 are sharp on main and not here. The largest true
angle among them is 1.12 degrees.

**Dropped.**

- Moving the cylinder's sample out to its true radius before the ray (the first version of this
  change): a cap of radius 25.01 mm over a 25 mm wall, both cut at the same angles, has its chord
  inside the true wall, and a ray from the true wall passed beside it.
- Allowing each triangle half its bend to the next one: it hid a 5 degree crease to the inside,
  where the lean of the triangle and the crease cancel.
- A radius from the width and the bend of one triangle: it is right for even rows only (a 4 mm
  rounding with a 6 degree first row read 5.33 mm and passed the limit of 4.76 mm).
- A fixed tolerance on the ray or on the angle: it would hide a real hook of that size.

**Limits.** A crease of less than 1.1 degrees is not a sharp edge, as before. The circle is an
estimate on a freeform face whose radius changes next to the edge.

**Cost to change.** Small: the exception is one function, and the edge test is one file. A later change
of either should compare all stored parts again.
