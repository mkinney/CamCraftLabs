---
issue: 1290
summary: "the crush hint waits until at least half of the rays that meet a wall inside the part first meet one that is cut, and the thicker-stock hint no longer counts a face that a later setup of the plan cuts"
---

## CamCraftLabs#1290 - the crush hint and the thicker-stock hint after the review of #1347

**Decided.** `was_cut` in `crates/machinability/src/hints.rs` counts the rays that meet a boundary
inside the part — a ray that reaches the far face meets material from jaw to jaw and says nothing —
and the hollow hint speaks only when the faces cut by an earlier setup are at least half of those
rays (`2 * made >= met`). A ray starts at one jaw and counts only the first wall that it meets: this
is not the share of all air between the jaws, and with two pockets side by side, one of them cut,
the answer depends on which pocket is nearer to that jaw. `open_sides` no longer counts a face that a later setup of the plan cuts
as a hanging side: a pocket or groove floor that a later setup cuts comes after the flip, and the
top and all sides are cut in one go.

**Why.** The review of #1347 reproduced both failures on ordinary parts. An 80 x 50 x 30 block with
a 3 mm recess on top and a 24 mm deep pocket from below got the crush hint in its bottom setup
while the part was still nearly solid, because one row of rays met the recess floor cut by the top
setup. A plate 60 x 40 x 6 with a pocket 3 deep on top and 1 deep below lost the thicker-stock
hint, because the floor of the pocket below counted as a hanging side, although the pocket is cut
after the flip. The housing of CamCraftLabs#1298, half air between the jaws, keeps the hint under
the new rule, and the recess block stays silent; both are now tests.

The recess block is rated with six sides, because the false hint was in its bottom setup, and the
tool from the top only makes no such setup.

**Dropped.** Keeping `made > 0` behind a stricter `is_hollow`: `is_hollow` asks whether the file
holds a cavity, not whether the air between the jaws is cut already, and the recess block has a
cavity, so it would still speak. A share other than one half: the review's housing is exactly
half, and one half is the plainest rule that keeps it and silences the recess block. Counting the
jaw-to-jaw rays in the share: they meet material throughout, and they would keep the hint off any
part with a solid web at jaw height, the housing included.

**Cost to change.** The share is one expression in `was_cut`; the test parts (`housing`,
`recess_over_pocket`, `plate_with_pockets`) pin both ends of it. A part where just
under half of these rays first meet a cut wall gets no hint until a later setup cuts more. No finding, severity or score depends
on a hint, and the exported report keeps all of them.
