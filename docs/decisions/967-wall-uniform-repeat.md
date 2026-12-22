---
issue: 967
summary: "MOLD-WALL-UNIFORM: at least three findings evenly spaced about the pull axis on like faces are one row (worst value, number of places, all faces), any others keep their rows, and on a large part a step counts only when finer samples of its faces find it too"
---

## CamCraftLabs#967 - mold check: one MOLD-WALL-UNIFORM row for a repeated feature

**Decided.** Two changes, in the order the issue asks for them.

The sampling first. The normal cap stays at 6000 samples (`sample::MAX_SAMPLES`), so every other
measure and rule is as before. When MOLD-WALL-UNIFORM finds a step on a part whose samples are wider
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
the inner wall (9 since the second review change, below).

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
(spacing above about 1.5 mm) the places of one feature can fall outside it and stay split.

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

**Second review change.** Two findings of the review at ad66f228.

- *One thickness cutoff for both looks.* The cutoff is the thick limit plus half the sample spacing.
  The second look used its own, finer spacing, so its cutoff was lower and a real step up to a wall
  between the two was lost (a 2 mm plate that steps to 4.05 mm). Both looks now use the cutoff of
  the normal samples (`tests/wall_step_plate.rs`).
- *The rows do not depend on where the part is.* The cup moved 2 mm gave 24 rows. Where the samples
  find the steepest spot of a smooth flute is chance, but the flutes themselves are evenly spaced.
  So the places on copies of one face are grouped first, by the middle of the faces: evenly spaced
  within 0.5 mm, in place of 25 % of the gap. If they are the same step is measured (third review
  change, below). The other places are grouped by the rules above. The cubes of the finer samples
  are counted from the middle of the part and not from zero.

The cup now gives the same 9 rows at each of the 8 places we tried: the inner wall gives two places
in place of one (the second, 2.05 mm within 4.39 mm, is the step of the flutes seen from inside). A turned cup gets other samples, so the count of its other rows differs (4 to 11
over four angles), with one row for the 16 flutes each time. The normal samples, which choose the
faces for the second look, are still counted from zero, as on main; so on another part a move can
still change which faces get the second look.

**Third review change.** The review at 8f592399 turned the cup by other angles: at 13 of 90 whole
degrees one flute was outside a limit (the smaller change at least 60 % of the larger, within 20 mm
along the axis), and then all 16 flutes had their own row. No limit on the found places is safe,
because where the samples find the step on each copy is chance. So the step itself is compared
(`turned.rs`): its two points are turned about the pull axis onto the other copy, and the wall is
measured there. Two copies are one row when each has the step of the other, with both walls within
0.1 mm plus an eighth of the change. Both limits on the found places are gone. On the cup, over 40
angles, a wall at a turned point differs by less than 0.2 mm; its flutes are one row at each of 184
angles from 0 to 92 degrees. A copy with half the change, or with a step that the others do not
have, is still not joined.

The second measure does not ask that the surface behind faces back within 45 degrees, as
`Field::wall` does: the step that is compared passed that test, and near its limit the flat
triangles of each copy decide by chance.

When the samples find a second place on some of the flutes, that place keeps its own row (42 of
the 184 angles).
