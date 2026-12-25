---
issue: 1262
summary: "a firm pair keeps its double count when its contact is mostly air: the L-shaped sides of a thin plate with a wall along one end stay the grip against the thin top of the wall, unless the wall is itself a firm grip with more contact"
also_issue: 1202
also_summary: "a firm pair keeps its double count when its contact is mostly air: the L-shaped sides of a thin plate with a wall along one end stay the grip against the thin top of the wall, unless the wall is itself a firm grip with more contact"
---

## CamCraftLabs#1262 - ways to hold: a firm pair that is mostly air keeps its double count

**Decided.** The rule of CamCraftLabs#1202 stays as it is. The contact of a pair that the vise takes
*firmly* (low on the part, over 1/5 of its height, not hollow) counts twice against a pair that is not
firm, however much of the box round it the contact fills. The two parts of the issue are therefore held
like this, and each has a test:

| Part, setup | Grip |
|---|---|
| `boss_wall_solid` and `boss_wall_cored` from +y (the wall at the top) | the sides, 60.0 mm apart, 100.0 mm² of 12.0 x 40.0 mm |
| `boss_wall_cored` from -y (the wall at the bottom) | the same sides |
| `boss_wall_solid` from -y | the underside and the top of the wall, 12.0 mm apart, 166.5 mm² of 60.0 x 9.0 mm: this pair is firm too, and has more contact |

No grip, finding or score changes: the code is the same as before.

**Why.** The sides fill only about a fifth of their box, because the plate and the wall are 2 mm thick.
But the jaws touch the part over its whole 40 mm. The top of the wall is a strip of 2 mm with a boss on
it, so it is a thin contact as well, and from +y it sits at the upper end of the part. The hole in the
boss leaves it 7.7 mm of the height, less than the fifth under which the advice says that the part may
tip. The reason in the advice already gives the area beside its box, so the reader sees that the
contact is mostly air.

**Dropped.** Three rules that take the double count from a pair that fills little of its box. Each moved
the jaws from the sides of an ordinary plate to something worse:

- When the other pair fills more of its box: a step of 2 x 2 mm at one corner of a plate moved the jaws
  from the sides to a boss.
- The same, only below half of the box: a 95 x 95 x 6 mm plate with one rib of 10 x 8 mm across the
  middle was gripped by the tip of the rib, halfway up. The comparison could also go in a circle
  between three pairs, and needed a second rule for that.
- The same, only for another pair that is itself low (tried in the review): two ribs across a plate
  still moved the jaws from the sides in some sizes.

The sides of the plate of CamCraftLabs#1202 fill 0.45 of their box, and those of thinner plates with
higher ribs less, so the fill does not tell a rim from the sides that have to stay the grip.

**Cost to change.** The rule is one comparison in `Weighed::gives_way` (`src/pair.rs`). The tests are in
`tests/hold_ways_boss.rs`, `tests/hold_ways_fill.rs` and `tests/hold_ways_area.rs`.
