---
issue: 1081
summary: "the B-rep edge carries the outward normals of its two faces at its middle, written by both readers from their exact surfaces; mold takes from them whether the edge is sharp and whether it is inside or outside, and falls back to the mesh when they are absent or unsound; densify no longer splits a whole grid step into two by rounding noise"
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
reader keeps a boundary segment whose (u, v) length is a whole number of grid steps within rounding
noise (`NOISE`, 1e-9).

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
  differs on 214 edges, 4 of them on the solids of this issue. Of the other 210, 201 go from sharp to
  tangent (128 sphere/torus, 24 between freeform faces, 18 cone/torus, 16 cone/cone, 9 plane/torus,
  6 torus/torus), and 9 from tangent to sharp: the edges where a cylinder of a mold half meets a cone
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

**Cost to change.** The field and where the two readers compute it: `machinability::brep`,
`machinability-web/src/step.rs` and `chart.rs`, and `tools/step-reader/step_to_json.py`; the call
sites of `is_sharp_edge` and `is_concave_edge` in `mold` and `moldability-plugin`. Code that moves or
mirrors a B-rep must move these normals with it (nothing outside the tests does so today). A reader
that wrote the normals of another convention would have to match the outward orientation.
