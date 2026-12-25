---
issue: 1262
summary: "the contact of a firm pair counts twice against a pair that is not firm, but only once when it fills less than half of the box round it and less than the other fills of its own: the L-shaped sides of a wall part give way to the underside and the top of its wall, and the sides of a plate keep the count against rib tips and bosses"
also_issue: 1202
also_summary: "the contact of a firm pair counts twice against a pair that is not firm, but only once when it fills less than half of the box round it and less than the other fills of its own: the L-shaped sides of a wall part give way to the underside and the top of its wall, and the sides of a plate keep the count against rib tips and bosses"
---

## CamCraftLabs#1262 - ways to hold: a firm pair that is mostly air does not count twice

**Decided.** A pair that the vise takes *firmly* (low on the part, over 1/5 of its height, not hollow;
the `firm` of CamCraftLabs#1202) has its contact count `WHOLE` (2) times against a pair that is not
firm. It counts once when both of these are true:

- the contact fills less than half (`SOLID`) of the box round it, and
- it fills less of its box than the other pair's contact fills of its own.

The box is the one round all the lands that count together: the length along the jaws without the
gaps, times the stretch from the lowest to the highest land, as in the test for a solid contact. The
fill is the whole contact over that box; the air behind the contact is not taken off.

The fill is compared between two pairs at a time, so three pairs can each give way to the next in a
circle. Then the count of CamCraftLabs#1202 alone decides (`best` in `src/weighed.rs`). That always
leaves a pair, so a part with faces to grip never loses its grip to the comparison.

**What changes.** All 181 stored `.brep.json` parts, with default settings and with each of the six
axes alone (1267 runs), against `main`: 3 runs change, the three of the issue. No finding and no
score changes.

| Part, setup | Before | Now |
|---|---|---|
| `boss_wall_solid` from +y | 60.0 mm apart, 100.0 mm² of 12.0 x 40.0 mm | 12.0 mm apart, 166.5 mm² of 60.0 x 9.0 mm |
| `boss_wall_cored` from +y and from -y | 60.0 mm apart, 100.0 mm² of 12.0 x 40.0 mm | 12.0 mm apart, 68.8 mm² of 30.0 x 7.7 mm, with the words about tipping |

**Why.** The sides of the two wall parts are an L-shaped rim that fills about a fifth of its box. The
underside and the top of the wall have more contact, fill their box better, and hold the part the same
way from both ends. The double count is for a grip that is substantial, not for a rim.

The sides of the 95 x 95 x 6 mm plate of CamCraftLabs#1202 fill 0.45 of their box, also under half. The
second condition keeps them: the rib tips fill 0.08 of theirs.

**Dropped.**

- The comparison of the two fills alone, without the half. Sides that fill 99 % of their box then lose
  the count to a boss that fills 100 %: a step of 2 x 2 mm at one corner of a plate moved the jaws from
  the sides to the boss.
- The box of one land for the contact of several. Crossed ribs that do not meet in the middle then
  count as full, and their tips are gripped again, as before CamCraftLabs#1202.
- One fixed fill for every pair. The sides of a thinner plate with higher ribs fill less than the 0.45
  above, down to the fifth of the wall parts, and have to stay the grip.

**Cost to change.** The fill is one field (`Weighed::fill`, from `Pair::contact` in `src/pair.rs`) and
the rule is one comparison in `Weighed::gives_way` (`src/weighed.rs`, moved out of `src/pair.rs`, which
passed 400 lines). The tests are in `tests/hold_ways_fill.rs`, `tests/hold_ways_boss.rs`,
`tests/hold_ways_area.rs` and `src/weighed_tests.rs`.
