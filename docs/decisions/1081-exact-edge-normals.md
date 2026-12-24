---
issue: 1081
summary: "the B-rep edge carries the outward normals of its two faces at its middle, written by both readers from their exact surfaces; mold takes from them whether the edge is sharp and whether it is inside or outside, and falls back to the mesh when they are absent or unsound; a torus face carries the radius of its tube and its side, and each rule with a least radius takes the true radius of the round next to a tangent edge, but none of a round that goes all the way round (the wall of a hole or a pin); densify no longer splits a whole grid step of a freeform face into two by rounding noise; MOLD-WALL-VAR takes no main wall from the round in the corner of two walls"
---

## CamCraftLabs#1081 - the edge verdict from the readers' exact surface normals

**Decided.** `machinability::brep::Edge` gains `normals: Option<[V; 2]>`, the outward surface
normals of its two faces (in `faces` order) at the middle of the edge. Both readers write them from
their exact surfaces: the Rust reader of `machinability-web`, from the chart of each face at the
edge's middle, and the OpenCascade reader of `tools/step-reader`, from a projection of the middle on
each face's surface and its normal there, turned by the face's orientation. When the Rust reader
turns a part that came out inside-out, it turns these normals too.

`mold::edge_normals` reads them when both are sound (finite, and of length over 0.5; they are turned
to unit first):

- `is_sharp_edge`: the edge is sharp when the sine of the angle between them is over `SHARP`, the
  limit of about 1.1 degrees that the mesh fit already uses, or when they point away from each other.
  The second part is for a feather edge: its normals are opposite, and their cross product is as small
  as that of tangent faces.
- `is_concave_edge`: the cross product of the normals is the direction of the edge, and with it each
  normal says how the other face rises. The mesh only says to which side of the edge a face lies. For
  a feather edge the cross product gives no direction, and the mesh decides as before.

Without sound normals the mesh decides both (`is_sharp`, `is_concave`). `densify` of the browser
reader keeps a boundary segment of a freeform face whose (u, v) length is a whole number of grid steps
within rounding noise (`NOISE`, 1e-9). The meshes of cones, spheres and tori stay as they were:
nothing is fitted to them where the file gives the surface, and another mesh moves the wall measures
that lie next to a limit.

**The radius next to a tangent edge.** An edge that the normals call tangent no longer counts as a
corner of radius 0, so a rule with a least radius needs the radius of the round there, and the mesh can
read far too large: a turned rim of 1.5 mm at a radius of 59 mm passed the 4.76 mm of `ROTO-CORNER`.
`mold::round_radius` gives the true one:

- A torus: `Face.radius` is the radius of its tube and `Face.concave` whether the round is an inside
  one, written by both readers from the surface. (Both fields were empty for a torus before. A reader
  of the B-rep that means a cylinder must ask for the kind; all of ours do.) `ROTO-CORNER` takes this
  radius alone; the mesh of the flat or the wall beside it is not asked.
- A freeform face: on an arc a point is the centre plus r times the normal, so two edges across the
  round from each other, with their exact normals, give r and the side. It is the mean radius of a
  round that bends unevenly, so `ROTO-CORNER` takes the smaller one of it and of the mesh at the edge.

**A round that goes all the way round is no corner.** A cylinder that turns by 5.2 rad (about 300
degrees) or more is a hole or a pin, not a corner. `mold::whole_round` says the same of tori and
freeform faces: the bend of a bore, a hole written as B-spline faces. How far a face turns comes from
an arc across the round (its ends lie on the circle of the round through its middle), else from the
normals of its two sides. Pieces add up only where they meet at an edge along the round, and only when
their radii are alike (at most 1.5 to 1, our own number). So the ring at the foot of a cup, whose pieces
meet at arcs across it, stays a corner of 90 degrees, a slot end one of 180, and the tight end of an
egg-shaped pocket a corner too. A larger radius in a hole means a larger hole, so the advice of these
rules was wrong there. Not seen as whole: a hole whose wall is part cylinder and part freeform, and a
torus that is cut off at a slant and has no arc across it. The wall round a bent bore counts for
`MOLD-WALL-VAR` as on main.

`ROTO-CORNER`, `MOLD-CORNER`, `CAST-FILLET`, `CAST-JUNCTION` and `RUBBER-CORNER` use both. The other rules
that ask for a radius or a sharp edge were read and need no change: the outside corners of
`MOLD-CORNER`, snap roots, bosses, ribs, gussets, hinges and knife edges take cylinders by their radius,
or only want to know that the edge is sharp. A B-rep without the radius or the normals (a stored
`.brep.json`) gets the findings that it had.

**The fluted cup has no `MOLD-WALL-VAR`.** Main says that its walls go from 6.00 to 7.21 mm (19 %), on
four files that are one solid; the reader's new mesh dropped that by chance. By the exact surfaces
(inner cone of 1.5 degrees, R7.5 flutes, R4 root round, floor at 6 mm) the walls along the cup are
5.53 to 5.79 mm once the draft that the rules ask for is taken out, and the floor is 6.00 mm: about 8 %
from the thinnest to the thickest, under the 12.5 % of polypropylene. The 7.21 mm is the way from a
flute to the root round, 7.07 to 7.39 mm on 1.3 % of the area. That is the corner of the wall and the
floor, and whether main reports it depends on the mesh (at 0.09, 0.07, 0.03, 0.02 and 0.01 mm
deflection it does, at 0.05 mm it does not, and neither on the stored `.brep.json`). So no finding is
the right answer, and the rule no longer takes a main wall from an inside torus with a smaller radius
than the nominal wall that runs tangent into another face (`root_rounds`). The cup now has no finding
at any of these meshes. A cylinder in the corner of two straight walls is not left out: that would
change main's answers on parts outside this issue.

**Why.** The mesh fits of CamCraftLabs#1075 and #1079 judge an edge by fitting its mesh rows. On the
meshes of CamCraftLabs#1081 they are wrong: a crease of 2.29 degrees between two freeform faces reads
as tangent, and tangent faces with different row counts and a flat into a fourth-order face read as
sharp (`edge_normals_tests.rs` has the three meshes, and shows both verdicts). Through the browser
reader the fit is wrong on the first two and on the creases of 8.77 and 2.59 degrees; the
fourth-order solid gets three rows there, and the fit reads it right.

The side needs the normals too. An exact "sharp" on a crease of a degree or two is no use when the
nearest triangle leans by more than that and calls an outside edge an inside one. Measured with the
browser reader, by the normals against by the mesh alone:

- A flat into a cubic Bezier, 1.5 to 8 degrees, nine bends each: 45 of 45 inside creases get
  `MOLD-CORNER` (30 by the mesh), and 0 of 45 outside ones (11 by the mesh).
- All 185 STEP files under `data/` (8,819 edges, each with both normals): the verdict sharp or tangent
  differs on 435 edges, 4 of them on the solids of this issue. Of the other 431, 422 go from sharp to
  tangent (264 sphere/torus, 65 cylinder/torus, 29 plane/torus, 24 between freeform faces, 18
  cone/torus, 16 cone/cone, 6 torus/torus), and 9 from tangent to sharp: the edges where a cylinder of a mold half meets a cone
  of 1.2 degrees (`clean-morgan`, `epoxy-clean`, `pin-clean`, `pin-draft-2`).
- On the stored parts no `MOLD-CORNER` place is new. The false ones on the cups, the lofts, the rubber
  rings and the mold halves go. Each sharp edge whose side changed is now an outside one; the seven of
  over 30 degrees among them were checked against the solid on a fine mesh.

**Dropped.**
- Putting the points where `densify` subdivides a boundary step on the surface, so that no point of a
  freeform face lies off it: it broke the mesh of `loft_boss.step` (tests/fine_mesh.rs of
  machinability-web, a gap of 5.35e-6 over the 1e-6 a watertight mesh allows), because a point of one
  face's boundary must be the very point of its neighbour's and only the chord points make that so
  (CamCraftLabs#258). It would need one sampling of each edge shared by its two faces, a mesher
  redesign. So the rows at x = 1.876, 5.602 and 9.114 of the rows example of the issue stay on their
  chords: a boundary step there is 4/3 of a grid step, a real fraction and no rounding noise. The edge
  verdict no longer reads them as surface points.
- Regenerating the stored `.brep.json` with the normals: the OpenCascade reader writes them now, so a
  re-run carries them, but that is data outside this issue.
- Taking the mesh fit away: a stored `.brep.json` and an older reader carry no normals, so the fit
  stays as the fallback, with its limits written down in `docs/mold.md`.

**Cost to change.** The fields and where the two readers compute them: `machinability::brep`,
`machinability-web/src/step.rs` and `chart.rs`, and `tools/step-reader/step_to_json.py`; the call
sites of `is_sharp_edge` and `is_concave_edge` in `mold` and `moldability-plugin`. Code that moves or
mirrors a B-rep must move these normals with it (nothing outside the tests does so today). A reader
that wrote the normals of another convention would have to match the outward orientation.
