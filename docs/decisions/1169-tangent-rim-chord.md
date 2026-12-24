---
issue: 1169
summary: "a rounding tangent to a convex cylinder lets its rim chord lean: the false MOLD-STRIP of a round post with tangent rounded ends is gone and its cylinder gets its MOLD-DRAFT, while a groove's hook is still found"
---

## CamCraftLabs#1169 - a tangent rounding's rim chord is no undercut

**Decided.** A face that shares a rim vertex with a convex cylinder and reaches the cylinder's
radius is a rounding tangent to it (`tangent_roundings` in `crates/mold/src/release.rs`). Such a
rounding lets its rim chord lean: a triangle whose own normal leans against the way out while the
face's own normal does not lean and turns back along it does not hold, both on the undercut ray
(`tangent_noise`) and on the facing test (`against`). Only a face the file knows to be convex
(`concave == Some(false)`) takes the release on the facing test; a face of unknown turn (a B-spline
end, CamCraftLabs#1064) is still judged by the surface through its corners. A face the file knows
to be concave (a groove, an inside round) is never a tangent rounding, so a groove's down-facing
ceiling is still found.

**Why.** The plugin's STEP mesher (0.1 mm deflection) meshes a torus rounding tangent to a cylinder
with a band of triangles at the rim whose normals lean against the pull by chord, up to -0.29
(about 17 degrees) for a 2 mm rounding on a 20 mm post: the rim's chord turns the first rows
against the way out while the surface is tangent there and turns back along it. That is legal under
the deflection criterion. The local heuristics of CamCraftLabs#1064 (the corner-mean normal, the
one-row patch) cannot tell this chord noise from a small real hook, because the two are locally the
same. What tells them apart is geometric: the rounding is tangent to the cylinder (it reaches the
cylinder's radius at a vertex it shares with the cylinder) and turns back along the way out.
Without it the three posts of the issue table (radius 20/10/12 mm, height 40/20/24 mm, rounding
2/4/3 mm) got a false MOLD-STRIP and no MOLD-DRAFT, the held cylinder being skipped by the draft
check, and 20 of the reviewer's 108 posts still showed the false undercut
([review of #1164](https://github.com/mkinney/CamCraftLabs/pull/1164#issuecomment-8016626203)).

**Dropped.** Keeping the corner-mean and one-row heuristics as the separator: they are locally
identical to a real hook. An exact vertex match between the two faces: their rim points can differ
in the last bits, so a vertex of the rounding counts as shared when it lies within `ROUND_EPS` of a
cylinder vertex. Releasing every tangent rounding on the facing test whatever the concave flag: a
groove, a concave torus sharing a rim with the wall, would then release its real down-facing
ceiling, so the release is kept to a face known to be convex.

**Known limit.** A real hook band that lies wholly inside the cylinder's radius on a tangent
rounding whose mid normal points along the way out is now released from MOLD-STRIP; its
down-facing part still gets MOLD-DRAFT, and a hook that stands out past the radius is still caught
by `stands_out` on the ray. A rounding of a post that stands wholly above the parting, whose mid
normal leans against the way out, is still held by its own normal, so its rim chord is not let
pass, but such a post has a real finding at its bottom anyway.

**Cost to change.** `tangent_roundings`, the early return in `against` and the guards in
`tangent_noise`, all in `crates/mold/src/release.rs`. The tests are in
`crates/moldability-plugin/tests/round_posts.rs` and in `crates/mold/src/release_tests.rs`.
