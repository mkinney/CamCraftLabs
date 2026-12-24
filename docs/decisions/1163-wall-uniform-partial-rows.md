---
issue: 1163
summary: "A MOLD-WALL-UNIFORM step over the tolerance at only some of the copies of a repeated feature is one row: the number of places it is measured at, no spacing, and only the faces of those places"
---

## CamCraftLabs#1163 - the copies of one wall step over the tolerance at only some copies are one row of the feature's pattern

Refs CamCraftLabs#1163, found on the fluted cup of CamCraftLabs#966 (`data/mold/parts/cup.step`,
18 MOLD-WALL-UNIFORM rows in the plugin at `c1b087b0`, where 0.3.6 gave 7); the file the issue
names (`crates/mold/src/ring.rs`, `crates/mold/src/copies.rs`, `crates/mold/src/repeat.rs`) comes
from CamCraftLabs#1061 and CamCraftLabs#1098; this branch is based on `main` and targets `main`.

**Decided.** A failed wall step that stands on the faces of a repeated feature, is the same step at
every copy of it and is under the tolerance at only some of them (`copies::fit` returns
`Place::Under`, CamCraftLabs#1061), is now grouped into one row of the feature's pattern instead of
going on as failed steps, one row per copy. `ring::repeats` partitions the failed steps: the
`Place::Under` steps on faces that have copies go into partial rows, grouped by the turns of the
feature (`copies::counts`), by one ring without the arc between the places (`repeat::one_ring`,
`same_ring` without `REPEAT_ARC_MM`, as the places of a partial pattern need not be evenly spaced),
by the faces of one feature (`repeat::steps_of_one`) and by the same change
(`repeat::same_change`), the same tests `repeat::rings` uses for the places that fit their pattern
(`crates/mold/src/partial.rs`). Each group is a `ring::Repeat` like any other: it shows the step with
the largest change and counts the places the step is measured over the tolerance at
(`copies::claims`, CamCraftLabs#1061). Unlike a full pattern, its faces are only those of the counted
places: a copy within the limit is not marked. Its turns are the turns of the feature, so `walls.rs` names no spacing
(`count < turns`: `uniform.repeat.some` or `uniform.repeat.like.some`), as the places of a partial
pattern are not evenly spaced. The failed steps that stand on no repeated feature, and the steps
whose copies differ (`Place::Differs`), go on as they were, one row each.

The fluted cup goes from 18 rows to 11: the nine single-copy rows become two rows of the 16-flute
pattern, "A like step of 0.96 to 1.06 mm is found at 10 places around the pull axis" and "A like
step of 0.85 to 0.95 mm is found at 7 places around the pull axis". The two upper height bands of
the cup (z about 48 to 57 mm) measure the same change (about 0.9 mm) and merge into the 7-place
row, as the ring window (`REPEAT_SPAN_MM`, 13 mm) holds them together; the issue reads the nine
rows as "two or three steps of one feature", and two rows is that.

**Changed after the review of CamCraftLabs#1184.**
- A group with one place is no partial row. Its steps go on as failed steps, so the row is on the
  faces they were found on. It was marked on every copy, with a text that named no places.
- Other samples of the same step join the row: a failed step, whatever way it failed, and a row of a
  smaller pattern. Such a sample is within `reach` of the step at a place the row counts, as
  `walls.rs` joins failed steps, and is no larger than the row says (`copies::square_change`, so a
  slanted reading on a ramp is not taken for a larger step). A step at a place that the row does not
  count, or a larger one, keeps a row of its own, so no reading is lost.
- A copy whose wall is off by exactly the tolerance of `copies::place` is taken as under it in this
  look (`TIE_MM`), so that rounding does not choose per position. The search of the full patterns is
  as it was.

**Why.** The issue's audit: the readings are real, but a user reads nine rows for what is two or
three steps of one feature. The mechanism: since CamCraftLabs#1061 a step whose ends stand on the
same walls at every copy but whose change is under the tolerance at some of them fails its pattern
with `Place::Under`, and no smaller pattern is tried for it (#1061, #1062), so `ring::repeats` left
it in `failed`; `walls.rs` then put the failed steps through `refine::near_groups` and
`repeat::rows`, and the places of a partial pattern are never evenly spaced about the pull axis
(the regularity test of `repeat::rings`), so each copy became a row of its own. On the cup the 16
flutes carry steps at z about 32 mm and z about 48 to 57 mm whose changes, 0.85 to 1.02 mm, are at
the border of `refine::tolerance`: the step is over the tolerance at 10 of the 16 copies in the
lower band and at 7 of them in the upper one.

**Dropped.** Grouping the steps whose copies differ (`Place::Differs`) into partial rows too: the
ramp steps of the arms of CamCraftLabs#1098 (`crates/mold/tests/wall_step_arms.rs`, where each row
with places states the height of the arms) were then captured, and the row claimed "0.55 ... 4
places, every 90.0 degrees", breaking `a_long_ramp_keeps_the_height_of_the_arms`. A step whose
copies differ is not one step on the feature; it goes on as a failed step, one row each, as before
CamCraftLabs#1163. Grouping in `walls.rs` (the rest path): the measured places and the range of
CamCraftLabs#1061 come from `copies::row_places` over the turns of the feature, which `walls.rs`
does not have, and the failed steps there stand on no feature. A spacing of `360 / count` for the
partial rows: as CamCraftLabs#1061 decided, the measured places of a partial pattern need not be
evenly spaced, and their average spacing is not the pattern's. Trying the smaller patterns for the
`Place::Under` steps (the divisors of CamCraftLabs#1062): CamCraftLabs#1061 dropped this for the
same reason, a row of places that are not a pattern of the part, and the Done means of this issue
ask for the number of the places the step is measured at, which `copies::row_places` gives.

**Cost to change.** The grouping window is `repeat::one_ring`'s (7.5 mm from the pull axis,
`REPEAT_JOIN_MM`, and 13 mm along it, `REPEAT_SPAN_MM`) with `repeat::same_change` (the 0.75
share): a different window moves which steps merge, and the test of the cup
(`crates/moldability-plugin/tests/fluted_cup.rs`) pins the rows it gives now, 11 rows with 10 and 7
places. The count is `copies::claims` over `copies::place`, the lax ray test of
CamCraftLabs#967: a stricter measure would move the counted places and the range, and the tests of
the cup and the medallion pin the numbers it gives now. The split between `Place::Under` (grouped)
and `Place::Differs` (one row each) is `copies::fit`'s: a step that should be one row but fails as
`Differs` stays a row per copy, as the arms of CamCraftLabs#1098 need.
