---
issue: 967
summary: "MOLD-WALL-UNIFORM: a step that is measured on every copy of its faces about the pull axis (three or more) is one row (worst value, number of places, all faces), the others are one row only when evenly spaced, on a large part a step counts when finer samples of its faces find it or only the normal samples do, and the samples and the pull axis come from the part, not from the world"
---

## CamCraftLabs#967 - mold check: one MOLD-WALL-UNIFORM row for a repeated feature

**Decided.** Two changes, in the order the issue asks for them.

The sampling first. The normal cap stays at 6000 samples (`sample::MAX_SAMPLES`), so every other
measure and rule is as before ("Second review change" says which samples this rule takes). When MOLD-WALL-UNIFORM finds a step on a part whose samples are wider
apart than the caller asked for, `refine.rs` samples the faces of the step again, spaced as if the
whole part had 24000 samples, and the rule reports only what the finer samples show. Faces of the
same kind and size as a face with a step are sampled again too. The fluted cup of CamCraftLabs#966
(about 29000 mm2 of surface) goes from 2.2 mm to 1.1 mm on these faces: the small-distance rows on
the smooth flute surfaces ("change 0.92 mm within 1.39 mm") vanish, and each of the 16 flutes
resolves into exactly one step (change 1.81 to 2.24 mm within 1.09 to 2.99 mm, the 16 places within
18 % of 22.5 degrees apart).

Then the rows: `walls::uniform` groups the findings that stand at the same distance from the pull
axis and near each other along it (the exact test is in "Review change") into one row: the worst value
(the largest change, as the existing cluster already reports), the number of places and all the
faces. Only three or more places whose angles about the pull axis are equally spaced within
`REGULAR_SHARE` (25 %) of the mean gap are one row, which says "every X degrees around the pull
axis": the count and the gap then give every place, so nothing is lost. Two places, or uneven ones,
keep a row each. The cup goes from 44 MOLD-WALL-UNIFORM rows to 8: the step that repeats at the 16
flutes, six places on the bottom face that are not evenly spaced, and the steepest transition of
the inner wall.

The cup is a dedicated test part: its SolidCraft script (`tools/mold-parts/fluted_cup.json`) and
stored output (`data/mold/solidcraft/fluted_cup.{step,brep.json}`, SolidCraft 0.68.0, read at
0.1 mm deflection) with `tests/fluted_cup.rs`, not an entry of the CamCraftLabs#232
expected-findings catalog.

**Why.** The issue's own numbers, reproduced on the issue's cup (`mold check cup.step --pull +z
--parting 1.3`, the default pp): 44 of 62 findings were MOLD-WALL-UNIFORM (the issue counted 64
at its SolidCraft), and the 1.39 mm row it questions is a sampling artefact: it is gone at 4x the
sample density, where the wall measures more gently, while a real step of about 2 mm within 1 to
3 mm remains at every flute. 2x the density (1.55 mm spacing, cap 12000) still splits the flutes
(33 rows), so 24000 is the smallest count that cleans this cup. Parts under about 6000 mm2 keep
their 1 mm spacing and get no second look.
The 16 flute steps are one feature repeated (the part is 16-fold symmetric about the pull), which
is what the issue asks to fold into one row.

**Dropped.** A cap of 24000 for every part: it gives the same 8 rows for the cup, but it slows every
check of a large part and doubled the time of the mold tests, past the CI limit. Finer samples only
within 5 mm of a found step: the place of a step along a smooth flute is arbitrary, so the patches
cut it into other places (17 rows). Finer samples only on the faces with a step: the normal samples
find no step on 5 of the 16 flutes, so the other 11 are not evenly spaced (18 rows). A finer
`--spacing` default: the spacing is the user's knob.
Exact rotational matching of the findings' positions: the findings are sampling noise on the
places (the cup's 16 places deviate from exact 22.5 degrees by up to about 2.6 degrees), so exact
matches would not group them; the (radius, height) window with a count does, and the window keeps
independent steps at other heights apart. Grouping every rule's findings: kept to the rule the
issue names; the signature can be passed over another rule's hits later. A 20-flute test part:
the issue's 20-flute count (75 rows) runs the same code path, and a second large fixture would
add no coverage. An expected.json entry for the cup: the CamCraftLabs#232 catalog pins a script
to six known SolidCraft commands and a note to #232, and the cup needs fillet, pattern and cone
commands; the dedicated test pins the cup instead.

**Open points.** The chained cluster of the inner wall (one row, faces F2 and F3 of the cup) marks
the mean of its places, which lands near the axis when the cluster chains around the part; the
grouping leaves it as its own row. The 7.5 mm window is fixed: on a part much larger than the cup
(spacing above about 1.5 mm) the places of one feature can fall outside it and stay split. ("Third
review change" ends both of these points.)

A step that the normal samples miss on every face of its kind and size is still missed, as before
this change.

**Cost to change.** `REPEAT_JOIN_MM` and `REGULAR_SHARE` are one constant each in `repeat.rs`;
`FINE_SAMPLES` is one in `refine.rs`. Extending the grouping to another rule is a pass over that
rule's hits with the same polar signature.

**Review change.** Places are one group only when every pair of them passes all of these tests
(`repeat.rs`), so steps of other features do not chain into one row:

- the same distance from the pull axis (7.5 mm), and within 13 mm of each other along it. The
  13 mm is our own choice, from the 12.1 mm that the sampled places of the cup's 16 flutes span;
- at least 5 mm of arc apart around the axis. Two steps one above the other at one angle are two
  steps, not a repeat about the axis;
- about the same change: the smaller is at least 75 % of the larger (the cup's flutes measure 1.81
  to 2.24 mm). A smaller step keeps its own row, so its measure is not hidden;
- matching faces: the faces pair up by kind and area (2 %), in any order. The face numbers do not
  count, so the same shape gives the same rows from any export.

**Second review change.** Two faults of the finer samples and of the grouping.

One limit for both looks. The thickest wall that counts was nominal / 0.6 plus half the spacing of
the samples in use, so the finer samples had a lower limit than MOLD-THICK. On a plate 2 mm thick
with a part 3.85 to 4.25 mm thick, neither rule said anything. Both looks now use the limit of
MOLD-THICK, from the normal spacing.

No real step is lost to the luck of the samples. A step only a little over the measuring tolerance
counts from two samples very near to each other. When the normal samples of the other rules show a
step and this rule's own samples show none within 5 mm, the step counts (`abrupt.rs`; see "Third
review change").

The result stays on the part. The samples were the first point in each cube of a grid that stands
still in the world, so the cup moved 2 mm had other samples on each flute, and the flutes no longer
measured the same step. This rule now takes its own samples, for both looks (`spread.rs`): only the
distances between the points decide which ones are kept. The samples of the other rules stay as
they are. The pull axis is the axis of the largest face that turns about the pull and goes round the
middle of the surface, or else that middle (`axis.rs`), and no longer the middle of the box.

Dropped: a better axis alone (the cup in the origin already had the right one; the samples made the
rows differ), a grid that turns with the part (a part with 16 equal flutes has no one direction to
turn it by, and the flutes still get different samples), and wider limits for one row (the row rule
stays).

Still open: the limit of MOLD-THICK comes from the nominal wall, whose samples stand in the world as
on main, so a wall just at that limit can still come and go when the part moves. In the two halves
of a mold, which touch, a ray can end on either half by rounding, with the same effect.

**Third review change.** Three faults, two of them with one cause: the row of the flutes depended on
where the samples found the step on each flute. The cup made 1.75 or 2 times larger had about 25 rows
on single flutes, and so had the cup with the triangles of one flute in another order.

The copies of the faces now decide (`ring.rs`). The copies of a face are found from the middles of
the faces of its kind and size, by even turns about the pull axis. A step on one copy is turned onto
every other copy, and the wall is measured there at both ends. When it is the same on all of them
(0.1 mm plus an eighth of the change), the step repeats, and all copies are looked at as one: steps
within 5 mm of each other after the turn are one row. A step that fails on some copy joins such a row
only when it is within 5 mm of it and at most a third larger; the row gives the largest change. So a
copy with a larger step keeps a row of its own. The steps that repeat on no pattern go
through the tests of "Review change" as before.

A step between faces that go round the axis is measured in the same way at 36 even turns, and then at
the numbers of copies that the part has. The six rows of the cup's floor were spots of one step that
goes all the way round. The cup now has 4 rows, at 0.85 to 3 times its size (2 at 0.6).

The short taper. The test for a step that only the normal samples show asked for the whole change
within 0.5 mm. A taper of 0.4 mm over 0.88 mm failed that, although the rule asks for 1.2 mm. There
is no such test any more: a step of the normal samples with no found step within 5 mm is kept, as on
main. `compound_angle` has its row back. A test with rays from a flat was tried, and still lost steps
on tubes, where the two points stand on two flats of the curved face.

The largest change. On a part without a second look, both sets of samples are as wide apart, and the
normal ones can show a larger change at the same place. That step then counts too, and the row gives
its change. Where finer samples were taken, they decide the change. Taking the larger one there as
well was tried: the numbers of the fluted cup then change when it moves or turns.

Dropped: wider windows, or windows that grow with the spacing (they join steps of other features, and
the places still wander), and the grouping by copies of 7a780e47, which compared every pair of
places and so still failed when one place had no match.

Still open: a feature narrower than the 10 degrees between two turns, in the wall across from a round
face, is not seen by the turns. If it has a step of its own there, over 5 mm away or over a third larger,
that step keeps its row.
