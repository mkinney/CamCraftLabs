---
issue: 1169
summary: "a rounding proven tangent to an outside cylinder is judged by its exact torus along the pull at hand, not by the chords of its mesh: the false MOLD-STRIP of a round post with tangent rounded ends is gone, and a bead, a groove or a rounding that really leans keeps its finding"
---

## CamCraftLabs#1169 - a tangent rounding's rim chord is no undercut

**Decided.** A triangle of a rounded end does not hold when the exact surface under it does not lean
against the way out. The exact surface is used only where it is proven
(`crates/mold/src/round_end.rs`):

- the face is a convex torus and shares an edge with a convex cylinder that is wider than its tube;
- the reader's exact normals of both faces on that edge point straight away from the cylinder's
  axis, within 0.001 (about 0.06 degree, the same limit as for a wall that runs along the pull):
  this is the test of tangency;
- all points that the two faces share are at one height, so the edge is a circle round the axis.

The circle, the cylinder and the radius of the tube then give the whole torus. Its normal is taken
at seven points of each triangle (corners, middles of the sides, middle) and compared with the way
out of the sample at hand, so the pull direction counts. When one of the seven leans by more than
0.001, the triangle is judged by its mesh, as before. Every other face is judged as before, so this
rule can only release, and only on a proven round.

**Why.** The plugin's STEP mesher (0.1 mm deflection) meshes a torus rounding tangent to a cylinder
with a band of triangles at the rim whose normals lean against the pull by chord, up to -0.29
(about 17 degrees) for a 2 mm rounding on a 20 mm post, while the surface is tangent there and turns
back along the pull. The tests on the mesh (CamCraftLabs#1064: the corner-mean normal, the one-row
patch) cannot tell this from a small real hook, because the two are locally the same. Without the
rule the three posts of the issue table got a false MOLD-STRIP and no MOLD-DRAFT, the held cylinder
being skipped by the draft check.

**Dropped.** Taking a face for tangent because it shares a rim point with the cylinder, and
releasing all of it when its one middle normal does not lean (the first version of this change): a
bead 1 mm high shares the rim too and lost its real undercut, and with a tilted pull the far side of
a true rounding lost samples that really lean
([review](https://github.com/mkinney/CamCraftLabs/pull/1195#issuecomment-8028274132),
[review](https://github.com/mkinney/CamCraftLabs/pull/1195#issuecomment-8028159393)). A limit on how
far the mesh points of the face may lie off the torus: the mesh puts points on the chords of the
rim, so they lie off it on a true rounding too.

**Known limit.** The rule needs the exact normals of the edge, which only a STEP file with its
surfaces gives. Without them, and for a rounded end that is not a torus (a B-spline end,
CamCraftLabs#1064), the tests on the mesh decide as before.

**Cost to change.** `crates/mold/src/round_end.rs`, and `exact` and one condition of `against` in
`crates/mold/src/release.rs`. The tests are in `crates/moldability-plugin/tests/round_posts.rs` and
`crates/mold/src/round_end_tests.rs`.
