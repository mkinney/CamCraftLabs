---
issue: 1064
summary: "A cylinder along the pull casts its undercut ray from its true surface (outside cylinders only), and an edge is sharp only when the two normals, seen across the edge, differ by more than 1.1 degrees plus the lean the mesh allows each one; ROTO-CORNER measures a torus or freeform rounding across its tangent edge from the mesh; the float of CamCraftLabs#970 loses its false MOLD-STRIP and ROTO-CORNER and shows its right MOLD-DRAFT"
---

## CamCraftLabs#1064 - a cylinder with tangent rounded ends gets a false strippable undercut and a false sharp corner

**Decided.** Three changes to how the mold check reads the mesh, and one new measure.

1. The undercut ray (`undercut::held_along`, used by the undercut check and by the side
   action). A sample of an outside cylinder that runs along the pull is moved onto the true
   cylinder (axis, origin and radius from the part file) before its ray is cast, with the true
   normal. The reader's chord triangles lie inside the true wall by the chord error, while a
   tangent face next to them (the rounded end of the float) is cut finer and stands further
   out, still inside the true radius: a ray from the chord met it, a false undercut of 0.05 %
   (about 0.012 mm). From the true surface the ray meets only what stands out past the wall.
   A hole is left as it was: the faces around a hole end at chords inside its true circle, so
   a ray from the true circle would meet them (the `hole_edge` test part showed this).
2. Sharp edges (`sharp::is_sharp`, moved out of `topo.rs`). The two normals are compared as
   seen across the edge (their part along the edge's own direction, read from the face's
   boundary triangles, is left out), and the edge is sharp only when they differ there by more
   than the old 1.1 degrees plus the lean the mesh allows each normal. A cylinder or sphere
   normal is exact (CamCraftLabs#428, #565) and allows none. A triangle of another curved face
   allows half its bend to the next triangle across the edge: a chord triangle is parallel to
   the surface somewhere inside it, so at its edge the true surface leans by about half the bend.
   A cone allows none at a curved rim, where its triangles run along its straight generators,
   and a bend wider than 45 degrees is a folded or flipped triangle, not a smooth face. An edge
   is still sharp only if the old test also calls it sharp, so this change can only take
   edges out.
3. ROTO-CORNER (`rotational_part::corners`) measures a tangent edge of a torus or freeform
   rounding: its radius across the edge, from the width of the nearest triangle and its bend,
   R = w / (2 sin(b / 2)) (`sharp::radius_across`). Before, such a rounding was reported only
   when its first triangle leaned enough to look like a sharp edge ("corner radius 0.00 mm").

**Why.** The issue's two false findings come from the mesh: the float's straight wall was held
by the chords of its own rounded ends, and its tangent edges read as sharp because the first
triangle of an 18 mm rounding leans 2.25 degrees from the plane it is tangent to, and its
nearest triangle along the round edge stands 3.6 degrees round the axis from the cylinder's
exact normal. Neither is a property of the part.

The third change keeps right findings: once the tangent edges of a 1 mm rounding are no longer
"sharp", the medallion's centre rounding (R1, under the 4.76 mm of ROTO-CORNER) and the fluted
cup's rim roundings would have dropped out of ROTO-CORNER; they are now reported with their
radius ("corner R0.97").

Each change was compared, main against this head, on every stored part (172 parts in
`data/mold` and `data/machinability`) under 8 settings each (pull along +Z, -Z, +X, -X, +Y, -Y,
rotational HDPE, sand-cast A356) and on the examples of CamCraftLabs#970 with their own
settings: 1375 checks, 16785 finding lines on main and 16311 on this head. Every line that
main gives and this head does not is one of these:

- 476 MOLD-CORNER on the four copies of the fluted cup (119 each): "sharp inside edges"
  between the rounded rim (an R1 rounding of the outside edges) and the flutes, and between the
  rim and the corner patches. Every edge there is the tangent edge of a rounding of the design
  script, and the rim rounding is an outside corner, so the finding was wrong in its reason
  and in its result.
- 14 MOLD-CORNER on the loft boss (two copies, 7 settings): the same finding, with 8 sharp
  inside edges in place of 9. The edge that drops is between two loft faces; the loft runs
  between two tangent-continuous sections (a rounded rectangle and a circle), so its ruled
  faces share their tangent plane along each ruling.
- The float: MOLD-STRIP 1 and ROTO-CORNER 2 (the issue), and under the default parting plane
  the straight cylinder F2 is no longer part of the real undercut of the rounded end (4 lines:
  "F0, F2" becomes "F0", "F2, F3" becomes "F3").
- 6 ROTO-CORNER that come back with the same faces in another grouping or with their measured
  radius (the medallion's centre rounding, the cup's rims, the round grommet).

The lines that only this head gives: the same regrouped findings, and the float's draft
findings (MOLD-DRAFT 4, CAST-DRAFT-SAND 1). Its straight cylinder has no draft, and a held
face gets no draft finding, so the false undercut hid them. `expected.json` now names
MOLD-DRAFT 1 for the float's own check, the same rule that the rotational check of a square box
gets (`the_passing_box_raises_no_rotational_rule`).

**Dropped.** A fixed tolerance on the ray or on the angle: an undercut of 0.01 mm past the true
wall must still hold (`a_cap_that_stands_out_past_the_wall_still_holds_it`), and a fixed angle
wide enough for the float would hide a real crease on a fine mesh. The slack from every
neighbouring triangle, without the edge direction: the sprue of the made mold halves (a 1 mm
cylinder, then a taper of 1.2 degrees) lost its real crease, because the triangles of its cone
fan far round the axis. Moving a hole's samples to the true circle: see above.

**Cost to change.** The sweep script is short (each stored part, 8 settings, the rule, text and
place of each finding, sorted and compared); a later change of the edge test should run it
again. The lean allowed per face is the one knob: a smaller one brings back false corners on
coarse roundings, a larger one hides creases below the mesh's own resolution.
