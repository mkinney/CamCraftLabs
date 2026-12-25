---
issue: 1100
summary: "MOLD-WALL-VAR measures the width of a land over the gentle faces it goes on over, does not take the face round a small hole for a rim, and counts the floor of a notch in the side of a solid part as a wall, but no ledge inside a part, foot between ribs or lap edge of a lid; a bevel steeper than about 14 degrees still ends the land"
---

## CamCraftLabs#1100 - how wide a land is

Refs CamCraftLabs#1100, the leftovers of CamCraftLabs#1080. The rule is `MOLD-WALL-VAR`
(`crates/mold/src/wall_var/land.rs` and `narrow_skin` in `wall_var/rim.rs`). The rim rule of
`1068-rim-ledge-and-taper.md` stands; only the width it compares with the nominal wall changes.

**Decided.** The shares are our own choices, with no source.

1. A chord goes on over the faces next to the skin that are within `PARALLEL` (about 14 degrees) of
   it, join it without a step, and are at most `LIKE_MOST` (10 %) of the measure higher or lower.
2. It also goes on over a hole at most a quarter as wide as the nominal wall (`SMALL_HOLE`).
3. A face that the part goes on past on three sides is the floor of a notch, a wall like the floor of
   a pocket, when all of this holds too (reviews of CamCraftLabs#1118 at a65341d1 and b85861f6):
   - the measure is thinner than the nominal wall,
   - the face across is not narrower than the nominal wall,
   - the open side looks out of the part: a ray from it meets no other wall,
   - the part is over the floor too: the notch has a roof,
   - the part behind the notch, straight in from its open side, near the floor, half way up and near
     the roof, is thicker than the nominal wall and at least as thick as the floor and the notch are
     high together. One height is not enough: it can be that of the floor of a box.

   A rim or a ledge on the outside ends with the part along its length too, unless a rib stands at
   each end. Such a foot or rim, flush with the bottom or the top of a box, has a wide face across
   and looks out of the part, but nothing is over it; with a rim over the foot, the wall of the box
   is behind them, thinner than the foot and the room over it are high. The last limit needs no knowledge
   of which walls are main walls, so it holds where the floor and the walls of a box differ.

   The lap edge of a lid -- a rebate along the edge of a plate -- is no wall, whether it runs through
   or stops short of the ends: nothing is over it either.

   A ledge inside a box or a cup does not end with the part: the wall is behind it, and it runs into
   a wall at both ends. It has two narrow faces and looks at the wall across. A lip at the foot of a
   frame has the whole foot under it, so the second limit alone does not find it; with a gap or a low
   wall across from it the lip looks out of the part too, but nothing is over it.

**Why.** `deep_hole` (a block 40 x 40 x 30 mm with a 4 mm hole) got 40.2 % because the chords from the
sides of its top to the hole are under 30 mm. The top beside the hole was left out as a ledge, and so
few measures stayed that the 6 mm under the hole passed the 5 % share. Point 2 alone takes the 8 mm
end from the range of `three_setups` (12.00 to 22.00 mm): half of its notch floors were left out as
ledges too. Point 3 keeps the 8.00 to 22.00 mm of `main`.

**Compared**, release build, pp and abs, against `main` at 104a19f9 and against b8861dc9, the `main`
before CamCraftLabs#1080:

- 336 stepped ends with a bevel and a flat, 1 and 0.5 mm, 1,344 runs: findings in 466 runs at
  b8861dc9, 284 at 104a19f9, 409 now.
- The stored parts of `data` at 2, 1 and 0.5 mm, 1,062 runs: `deep_hole` loses its finding, the thick
  end of `machinability_demo` goes from 30.00 to 30.50 mm (its wall is that thick at the boss), and
  the thin end of `keychain` at 2 mm goes from 1.28 to 1.32 mm. Nothing else changes.
- Boxes, frames, trays and channels with a ledge or a lip inside, a rebate, or a ledge outside between
  two ribs, at 1 and 0.5 mm, 2,880 runs, against `main` at 4ec70ee0, before the last two limits of
  point 3: no run changes. Without the first three limits, 214 of them had a finding that `main` does
  not give.
- With all five limits, random sets at 1 and 0.5 mm against `main` at 4ec70ee0, no run changes on:
  - 900 boxes and frames with feet, rims and ledges outside, 0 to 3 ribs a side, ledges inside, windows
    and missing sides (3,600 runs; with the first three limits alone 36 change),
  - 300 plates with a rebate (1,200 runs; with the first three limits alone 289 change),
  - 500 frames with a lip at the foot and a gap or a low wall across from it (2,000 runs),
  - 500 boxes with a foot, or a foot and a rim, between ribs 0.8 to 2.5 times as thick as the wall
    (2,000 runs).
- 300 solid blocks with one or two notches (1,200 runs), all five limits: 61 runs have a new finding, 18
  another range, and 6 lose their finding (3 blocks).

`clean`, a solid block, still has no finding, where b8861dc9 gave 13 % against the limit of 12.5 %.

**Dropped.**
- A chord that goes on over a bevel of any slope gives 439 of the 466 findings, but it makes the lip
  of `a_bevel_and_a_flat_do_not_make_a_lip_a_wall` a wall (50 %), which the ruling on
  CamCraftLabs#1080 at 1c085261 decided is none.
- A test that the corner of a wide face is not narrow (a disc as wide as the nominal wall fits there).
  No item of the issue needs it, and with it the 0.60 mm web of `machinability_demo` falls under the
  5 % share and leaves the range.

**Limit.** A notch that is open at the top as well as in front, a step in the edge of a block, has no roof:
its floor is left out as a ledge when it is narrower than the nominal wall, as on `main`. A foot close
under a rim, both between ribs, on a wall thicker than the nominal one and than the foot and the room
over it are high has the shape of a notch in a solid part and can count as a wall.

**Cost to change.** `SMALL_HOLE` is a constant of `wall_var/land.rs`; `PARALLEL` and `LIKE_MOST` serve
the rest of the rule too.
