---
issue: 1081
summary: "the B-rep edge carries the outward normals of its two faces at its middle, written by both readers from their exact surfaces; mold judges the edge from those normals when they are sound and falls back to the mesh fit of CamCraftLabs#1075 and #1079 when they are not, and densify no longer splits a whole grid step into two by rounding noise"
---

## CamCraftLabs#1081 - the edge verdict from the readers' exact surface normals

**Decided.** `machinability::brep::Edge` gains `normals: Option<[V; 2]>`, the outward surface
normals of its two faces (in `faces` order) at the middle of the edge. Both readers write them from
their exact surfaces: the Rust reader of `machinability-web`, from the chart of each face at the
edge's middle, and the OpenCascade reader of `tools/step-reader`, from a projection of the middle on
each face's surface and its normal there, turned by the face's orientation. `mold::sharp::is_sharp_edge`
judges the edge from them when both are sound -- finite and of length over 0.5 -- and the edge is
sharp when the angle of the two unit normals is over `SHARP`, the sine of about 1.1 degrees the mesh
fit already uses; the triangles of the first ring are not consulted. A file without them, or a normal
that is not sound, falls back to the mesh fit `is_sharp`. The normals are turned to unit before the
comparison, so a reader may write them of any length. `densify` of the browser reader keeps a
boundary segment whose (u, v) length is a whole number of grid steps within rounding noise
(`NOISE`, 1e-9): a ratio of 1 does not become 2 parts, and no point is put half way along the chord
of a whole step.

**Why.** The mesh fits of CamCraftLabs#1075 and #1079 judge an edge by fitting its mesh rows. On the
shapes of CamCraftLabs#1081 they read the wrong verdict: a crease of 2.29 degrees between two
freeform faces as tangent, and tangent faces with different row counts and a flat into a
fourth-order face as sharp. They also take each mesh point as a point of the surface, but the
browser reader puts the points where it subdivides a boundary step on the step's chord, so an 8.77
and a 2.59 degree inside crease were lost through the reader. The true normal at the edge settles
all of it without a fit, and both readers have the exact surface. The six reproduction solids of the
issue, read from the files they are stored as, give 2.29, 0, 0, 8.77, 2.59 and 0 degrees at the
crease edge, in both face orders and through both readers. On the stored parts the two verdicts
differ on 73 edges, all tangent torus edges that the fit called sharp and the exact normals read as
tangent; no crease of CamCraftLabs#1078 or #1079 is lost.

**Dropped.**
- Putting the points where `densify` subdivides a boundary step on the surface, so that no point of a
  freeform face lies off it: it broke the mesh of `loft_boss.step` (tests/fine_mesh.rs of
  machinability-web, a gap of 5.35e-6 over the 1e-6 a watertight mesh allows), because a point of one
  face's boundary must be the very point of its neighbour's and only the chord points make that so
  (CamCraftLabs#258). It would need one sampling of each edge shared by its two faces, a mesher
  redesign. The chord points stay chords, within the 0.1 mm deflection, and the edge verdict no
  longer reads them as surface points, so the creases are found through the reader.
- Regenerating the stored `.brep.json` with the normals: the OpenCascade reader writes them now, so a
  re-run carries them, but that is data outside this issue.
- Taking the mesh fit away: a stored `.brep.json` and an older reader carry no normals, so the fit
  stays as the fallback, with its limits written down in `docs/mold.md`.

**Cost to change.** The field and where the two readers compute it: `machinability::brep`,
`machinability-web/src/step.rs` and `chart.rs`, and `tools/step-reader/step_to_json.py`; the mold
call sites of `is_sharp_edge`. The `NOISE` rule of `densify` and the soundness gate of
`is_sharp_edge` are local to their files. A reader that wrote the normals of another convention would
have to match the outward orientation the mold expects.
