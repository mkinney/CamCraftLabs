---
issue: 967
summary: "MOLD-WALL-UNIFORM: at least three findings evenly spaced about the pull axis on like faces are one row (worst value, number of places, all faces), any others keep their rows, and the sample cap moves 6000 to 24000 so the fluted cup's reported wall steps are the part's own, not the sampling"
---

## CamCraftLabs#967 - mold check: one MOLD-WALL-UNIFORM row for a repeated feature

**Decided.** Two changes, in the order the issue asks for them.

The sampling first: `sample::MAX_SAMPLES` moves from 6000 to 24000, so a part the size of the
fluted cup of CamCraftLabs#966 (about 29000 mm2 of surface) is sampled near 1.1 mm instead of
2.2 mm. The issue's cup then reports its wall steps as the part's own: the small-distance rows
on the smooth flute surfaces ("change 0.92 mm within 1.39 mm") vanish, and each of the 16 flutes
resolves into exactly one step (change 1.81 to 2.24 mm within 1.09 to 2.99 mm, the 16 places
within 18 % of 22.5 degrees apart).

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
(33 rows), so 24000 is the smallest cap that cleans this cup; the cost is 0.26 s to 2.3 s of the
release check on this part, and parts under about 6000 mm2 keep their 1 mm spacing unchanged.
The 16 flute steps are one feature repeated (the part is 16-fold symmetric about the pull), which
is what the issue asks to fold into one row.

**Dropped.** A finer `--spacing` default instead of the cap: the spacing is the user's knob and
the cap is the system's own widening; the reported distances should be trustworthy without a flag.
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
(spacing above about 1.5 mm) the places of one feature can fall outside it and stay split.

**Cost to change.** `REPEAT_JOIN_MM` and `REGULAR_SHARE` are one constant each in `repeat.rs`;
`MAX_SAMPLES` is one in `sample.rs`. Lowering the cap returns the coarse behaviour and its
artefacts; extending the grouping to another rule is a pass over that rule's hits with the same
polar signature.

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
