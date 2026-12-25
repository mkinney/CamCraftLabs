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
  smaller pattern (see the second change below for how far a sample reaches).
- A copy whose wall is off by exactly the tolerance of `copies::place` is taken as under it in this
  look (`TIE_MM`), so that rounding does not choose per position. The search of the full patterns is
  as it was.

**Changed after the second review of CamCraftLabs#1184.** The rows were right on arms 10 mm wide
and not on other widths: a sample joined only within `reach` (5 mm) of a sample that was in the group
from the start, but a step runs along the whole width of its feature.
- The row follows the step. Each sample that joins is turned onto every place that the row counts
  and is a place of the step there too, until nothing more joins, as `walls.rs` chains failed steps.
  The turn comes from the faces of the sample, so a sample on a copy that the row does not count adds
  no place.
- Two partial rows are one when each place of the smaller one is a place of the larger one. The
  places are compared, not their number: the same number does not prove the same arms. A row of a
  whole smaller pattern (every second arm) joins in the same way, and brings its faces.
- A gap of up to 15 mm between two samples (`GAP`) does not split a step when the step is measured
  between them, at least once in each millimetre: the same faces, the same walls, over the tolerance.
  A longer reach without the measure would join two steps that stand side by side.
- A sample that is a little larger than the row says joins it (`same_change`, as `ring.rs` does for a
  whole pattern), and the row then shows that sample and its range goes up to it. Before, a step read
  as 0.34 and 0.35 mm kept a row for each reading. A step with a larger change keeps its own row.

On a sweep of 6048 generated parts with one step on each arm (3 to 6 arms, 4 to 40 mm wide, one low arm at each position, two
walls, four pairs of heights, two ramps, the low arm's ramp 0 to 0.2 mm later) `main` gives 22 876
rows and this 10 804. No part has more rows than on `main`, no face that `main` marks is lost and no
low arm is marked. Of the 1512 parts whose arms are one step by `copies::place`, 1475 give one row (1
on `main`).

**Changed after the third review of CamCraftLabs#1184.** On arms with two steps, one above the other,
two different steps could become one row, and the text named only one of them.
- A sample or a row joins only when it is at the same part of the wall: the walls of the two share more
  than 40 % of the smaller change (`PART_SHARE`, `crates/mold/src/partial/readings.rs`). The value is
  our own, between two measures: some samples of one step of the fluted cup, whose walls taper, share
  less than 45 %, and two different steps on arms that differ were seen to share 38 %. The room between
  the two is small. A half, as in `copies::claims`, gives the cup 12 rows; a third loses a step on one
  of 1296 parts.
- The walls are compared as measured squarely to the flat face. The ray of a sample on a ramp runs along
  the ramp's normal and is longer than the wall, so 2.00 to 2.35 mm reads as 2.83 to 3.32 mm on a 45
  degree ramp. This is done only where the ray lands on a flat face; the cup has none.
- A row of a whole pattern joins only when all the turns of one of its samples are places of the row.
  The turns were asked of any sample, so a step on every arm joined a row that left one arm out.

On 1200 random parts with two steps on each arm (3 to 6 arms, 1 to 8 mm between the steps) `main` gives
5720 rows and this 4366. No step that `main` names and no face that it marks is lost; 38 parts have a
step named that `main` does not name. 25 parts have more rows than on `main`: where two steps are near
each other, `main` reads them as one, or names only one of them.

**Left as on `main`.** A part with no round face takes the middle of its surface as the axis
(`axis::Axis::of`), and one low arm moves that middle. On four arms 8 mm wide the turned step then
stands on the ramp of another arm, reads as `Place::Differs`, and gives a row per arm. The other 32
of the 1512 parts that keep more than one row are also narrow (4 to 12 mm); they were not measured
one by one. The axis serves every row of this rule, so it is not changed here.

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
