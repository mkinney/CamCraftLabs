---
issue: 1100
summary: "MOLD-WALL-VAR measures the width of a land over the gentle faces it goes on over, does not take the face round a small hole for a rim, and counts the floor of a notch as a wall; a bevel steeper than about 14 degrees still ends the land"
---

## CamCraftLabs#1100 - how wide a land is

Refs CamCraftLabs#1100, the leftovers of CamCraftLabs#1080. The rule is `MOLD-WALL-VAR`
(`crates/mold/src/wall_var/land.rs` and `narrow_width` in `wall_var/rim.rs`). The rim rule of
`1068-rim-ledge-and-taper.md` stands; only the width it compares with the nominal wall changes.

**Decided.** The shares are our own choices, with no source.

1. A chord goes on over the faces next to the skin that are within `PARALLEL` (about 14 degrees) of
   it, join it without a step, and are at most `LIKE_MOST` (10 %) of the measure higher or lower.
2. It also goes on over a hole at most a quarter as wide as the nominal wall (`SMALL_HOLE`).
3. A face that the part goes on past on three sides is the floor of a notch, a wall like the floor of
   a pocket. A rim or a ledge ends with the part along its length too.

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
  three runs of `keychain` move by at most 0.01 mm. Nothing else changes.

`clean`, a solid block, still has no finding, where b8861dc9 gave 13 % against the limit of 12.5 %.

**Dropped.**
- A chord that goes on over a bevel of any slope gives 439 of the 466 findings, but it makes the lip
  of `a_bevel_and_a_flat_do_not_make_a_lip_a_wall` a wall (50 %), which the ruling on
  CamCraftLabs#1080 at 1c085261 decided is none.
- A test that the corner of a wide face is not narrow (a disc as wide as the nominal wall fits there).
  No item of the issue needs it, and with it the 0.60 mm web of `machinability_demo` falls under the
  5 % share and leaves the range.

**Cost to change.** `SMALL_HOLE` is a constant of `wall_var/land.rs`; `PARALLEL` and `LIKE_MOST` serve
the rest of the rule too.
