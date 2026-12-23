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
to. A row claims the number of those measured places, `copies::step_changes` of its steepest step,
the worst value its text shows. The undercut of the issue's example claims 8 places now, the 8 of
the 36 turns that have the step over the tolerance, and not 36.

The first turn is not measured again: the step was found there, by the stricter measure of
`refine::find`, so the place counts with the change it was found with. The ray of `wall_at` starts
0.5 mm outside the part, and a body nearer than that (a plate 0.2 mm under one of nine pads) stops
it; the row then said 8 of 9 places. At the other turns such a body still makes the copies differ.

Then the text. The steps of one row are the steps of one feature or the same step sampled on faces
of one kind (`repeat::same_change`, `repeat::same_kinds`), so their changes can differ by up to
about a third and still be one row, yet the row said "The same step" whatever the spread. `walls::uniform`
now shows the range the changes measured at the row's places run to when they do not show the same
change at two decimals: "A like step of 2.09 to 2.15 mm is found at 16 places, every 22.5 degrees
around the pull axis" for the flutes of the cup, while the undercut, whose 8 places all measure
15.00 mm, keeps "The same step is found at 8 places". The new text is the catalog key
`uniform.repeat.like`; `uniform.repeat.every` stays for the rows whose changes show the same.

The turns stay apart from the places: `ring::Repeat::turns` is the turns of the pattern and
`ring::Repeat::count` the measured places. A row names a spacing, "every {gap} degrees" with
`360 / turns`, only when its step is at every turn of the pattern (`count == turns`). A partial
pattern names none: the undercut's 8 places are 8 of the 36 turns, not evenly spaced,
and not 8 places every 10 degrees, and `360 / count` would be an average, not a spacing. Its text is
`uniform.repeat.some` ("The same step is found at 8 places around the pull axis.") or
`uniform.repeat.like.some` with the range.

With the smaller patterns of CamCraftLabs#1062 (`copies::counts` tries every divisor of the
copies, largest first) the two rules meet: a step whose ends stand on the same walls at every copy
but whose change is under the tolerance at some of them fails its pattern, and would then pass a
smaller one through only the copies where it is over, a row of places that are not a pattern of
the part (the cup gave a fifth row, "4 places, every 90.0 degrees"). `copies::fit` says why a
pattern fails: when the copies differ (`Place::Differs`, the arms of two thicknesses of #1062) the
smaller patterns are tried; when the walls are the same and the step is under the tolerance
(`Place::Under`) none is, and the step goes on as a failed step, as before #1062. `copies::fit`
looks at every turn before it answers, and a turn where the copies differ wins over one under the
tolerance: stopping at the first turn that is not a step made the answer hang on the order of the
copies (nine pads with steps of 0.40, 0.27 and 0.65 mm in turn gave `Under` for the 0.40 mm step,
and `Differs` with the 0.27 and 0.65 mm pads swapped).

**Why.** The issue's audit found 11 of the 54 such rows on the stored parts (pull +Z) claiming
more places than have the step, all of them on milling parts and mold halves, while the 22 rows on
the molded parts were right; `machinability/solidcraft/undercut` claimed 36 and has 8, and a disc
with three pads of +0.4 mm and one of +0.25 mm, under the tolerance, gave "4 places". The count was
the pattern's turns and the step was not over the tolerance at every one of them, and the text said
"the same step" whatever the spread of the row's changes. The probe over the 172 stored B-reps,
pull +Z, after the change: no row claims more places than it measures, the cup keeps its 36, 36, 16
and 16 place rows, and the undercut keeps its row at 8.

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
