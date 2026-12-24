---
issue: 1061
summary: "MOLD-WALL-UNIFORM counts the places its step is measured over the tolerance at, not the turns of the pattern, and a row whose steps show different changes gives the range as a like step instead of the same step"
---

## CamCraftLabs#1061 - a grouped MOLD-WALL-UNIFORM row can count too many places

Refs CamCraftLabs#1061, found in the triage of CamCraftLabs#977 (head `83ed3f78`). The file the
issue names (`crates/mold/src/ring.rs`, `on_every_copy` and `wall_at`) and the stored parts it
probes come from CamCraftLabs#977; this branch is based on `main` and targets `main`.

**Decided.** Two changes to the rows of MOLD-WALL-UNIFORM, and tests for the issue's two Done
means.

The number of places first. A row of a step that repeats about the pull axis used to claim the
number of turns of the pattern: `ring::Repeat::count` was `n`, so "The same step is found at 36
places" said the step stood at all 36 turns of the look. It does not always. `ring::repeats` now
measures the step at every turn of its pattern and counts a place only when the step is there:
`copies::place` turns the step's two samples onto the turn, asks `copies::wall_at` for the wall
at each, and returns the change measured there when both ends stand on the same walls as at the
first turn and that change is over `refine::tolerance`, the same test `refine::find` holds a step
to. A row claims the number of those measured places (`copies::row_places`).

A row holds many samples of one step, and they do not all pass at the same turns: where one of four
arms has its ramp 0.1 mm further out, some samples beside the ramp meet another face there. So the
row claims the places of the step that is measured at the most of them, among its steps like the
largest change (`repeat::same_change`), and of equal ones the largest change. Each claimed place is
still measured with one step of the row. Before the review of 18cd40b6 the row took the last of its equal steps,
which depends on the order of the samples: four arms that all have the step gave "2 places" or none.

**The undercut has the step at 36 turns, not 8.** The issue names `undercut` as 36 claimed and 8
real, and an earlier head said 8. That was the count of one arbitrary step: the steps of 15.00 mm
in the row pass at 2 to 36 turns. The part shows which is right. Its cavity under the pocket covers
every point nearer than 8 mm to the axis (a wall of 5 mm) and none farther than 15.1 mm, and the
block reaches 20 mm (a wall of 20 mm). So each direction has the change of 15 mm. A pair of samples
at the long side of the cavity, turned to the short side, stands on one wall with both ends.

The first turn is not measured again: the step was found there, by the stricter measure of
`refine::find`, so the place counts with the change it was found with. The ray of `wall_at` starts
0.5 mm outside the part, and a body nearer than that (a plate 0.2 mm under one of nine pads) stops
it; the row then said 8 of 9 places. At the other turns such a body still makes the copies differ.

Then the text. The steps of one row are the steps of one feature or the same step sampled on faces
of one kind (`repeat::same_change`, `repeat::same_kinds`), so their changes can differ by up to
about a third and still be one row, yet the row said "The same step" whatever the spread. `walls::uniform`
now shows the range the changes measured at the row's places run to when they do not show the same
change at two decimals: "A like step of 2.09 to 2.15 mm is found at 16 places, every 22.5 degrees
around the pull axis" for the flutes of the cup, while the undercut, whose 36 places all measure
15.00 mm, keeps "The same step is found at 36 places". The range always holds the largest change
of the row, as the row shows it. The new text is the catalog key
`uniform.repeat.like`; `uniform.repeat.every` stays for the rows whose changes show the same.

The turns stay apart from the places: `ring::Repeat::turns` is the turns of the pattern and
`ring::Repeat::count` the measured places. A row names a spacing, "every {gap} degrees" with
`360 / turns`, only when its step is at every turn of the pattern (`count == turns`). A partial
pattern names none: its places are not evenly spaced, and `360 / count` would be an average, not a
spacing. Its text is `uniform.repeat.some` ("The same step is found at {n} places around the pull
axis.") or `uniform.repeat.like.some` with the range.

With the smaller patterns of CamCraftLabs#1062 (`copies::counts` tries every divisor of the
copies, largest first) the two rules meet: a step whose ends stand on the same walls at every copy
but whose change is under the tolerance at some of them fails its pattern, and would then pass a
smaller one through only the copies where it is over, a row of places that are not a pattern of
the part (the cup gave a fifth row, "4 places, every 90.0 degrees"). `copies::fit` says why a
pattern fails: when the copies differ (`Place::Differs`, the arms of two thicknesses of #1062) the
smaller patterns are tried; when the walls are the same and the step is under the tolerance
(`Place::Under`) none is, and the step goes on as a failed step, as before #1062. (Since
CamCraftLabs#1098 such a step tries the smaller patterns after the steps of the larger one are
grouped, and only when none of those is near: the cup keeps its rows, and arms over and under the
tolerance in turn give one row. The range takes the largest change found at each place. Two samples of one
flat ramp over a flat face count with the cosine of its slope when a row chooses the sample it shows,
as their rays are longer than the wall: `copies::square_change`. A row can hold two steps, one above the
other, as the flat between them is a face of both: the places and the range are those of the step that
the row shows, and a turn that this step misses is a place when the samples of that copy show it with
the same walls.) `copies::fit`
looks at every turn before it answers, and a turn where the copies differ wins over one under the
tolerance: stopping at the first turn that is not a step made the answer hang on the order of the
copies (nine pads with steps of 0.40, 0.27 and 0.65 mm in turn gave `Under` for the 0.40 mm step,
and `Differs` with the 0.27 and 0.65 mm pads swapped).

**Why.** The issue's audit found 11 of the 54 such rows on the stored parts (pull +Z) claiming
more places than have the step, all of them on milling parts and mold halves, while the 22 rows on
the molded parts were right; for `machinability/solidcraft/undercut` it found
8 where the row claimed 36 (with one step of the row, see above), and a disc
with three pads of +0.4 mm and one of +0.25 mm, under the tolerance, gave "4 places". The count was
the pattern's turns and the step was not over the tolerance at every one of them, and the text said
"the same step" whatever the spread of the row's changes. Of the 177 stored
B-reps, pull +Z and +X, two rows are partial now: the relief of the medallion (11 places)
and one of the draft-tormach mold halves (3 places). `main` claimed 36 for both. The other rows that
`main` gives 36 places have one step that is measured at all 36 turns.

**Dropped.** Not letting a larger failed step join a row, the issue's own trial: it gives 9 of the
54 rows and not the measured count the Done means ask for, and a failed step within reach of a
measured place is a step of the feature, the mesh of a curved face not being the same on each copy
(CamCraftLabs#967). The range of the changes of every step of the group: a group holds the steps of
joiners of another feature within reach, so the cup's flutes would run from 0.69 to 2.15 mm and
name steps that are not at the row's places; the range is the changes measured at the places the
row claims. A spacing of `360 / count`: for a partial pattern the measured places need not be
evenly spaced, and their average spacing is not the pattern's.

**Cost to change.** The places and the range come from `copies::place`, which measures with
`copies::wall_at`, the lax ray test of CamCraftLabs#977 (no facing or ball test, so that flat
triangles near the limit do not decide by chance); a stricter measurement would move the counted
places and the range, and the tests of the cup pin the numbers it gives now. The tolerance of a
counted place is `refine::tolerance`, a step's own; a different test would take the row's text and
its tests with it.
