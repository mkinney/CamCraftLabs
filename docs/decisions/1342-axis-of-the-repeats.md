---
issue: 1342
summary: "the pull axis of a part without a round face is the centre of the faces that repeat about it, not the middle of its surface: a low arm no longer moves the axis, and a wall step on narrow arms is one row with the number of places again"
---

## CamCraftLabs#1342 - the axis of a part without a round face is the centre of its repeats

Refs CamCraftLabs#1342, found in the second fix round of CamCraftLabs#1184 (for CamCraftLabs#1163);
the file the issue names (`crates/mold/src/axis.rs`) comes from CamCraftLabs#967, and
`copies::place` from CamCraftLabs#1061; this branch is based on `main` and targets `main`.

**Decided.** `walls::uniform` refines the pull axis before it reads the steps of
MOLD-WALL-UNIFORM: after `axis::Axis::of`, `Axis::steady` (`crates/mold/src/axis.rs`) places the
axis where the repeats are. `Axis::of` records whether a turned face placed the axis (`turned`); a
part with one keeps its axis, as every round part does. A part without one had the middle of its
surface, and one low arm moves that middle: 0.119 mm on the part of the issue, at every position of
the low arm. The step of another arm, turned about the moved axis, then stands on the ramp of this
one, and `copies::place` reads `Place::Differs`: a row per arm. `steady` takes the middles of the
faces that repeat about the axis (`copies::middles`, `copies::copies`), drops the rings that are
one set of faces, and fits the largest ring: the least-squares centre about which the middles turn
into one another at the even turns of the ring. It takes the centre when the ring turns about it
within `copies::COPY_MM` (0.5 mm, the tolerance the copies are matched at) and the centre lies
within `STEADY_MM` (1.0 mm, our own choice) of the middle; otherwise it keeps the middle, as a part
whose faces do not repeat keeps today. `copies::COPY_MM` is `pub(crate)` for this. The axis serves
every row of this rule, so every row of a part without a round face can move with it; the stored
parts keep their findings (below).

The width test of `crates/mold/tests/wall_step_partial.rs` no longer leaves out the part of the
issue, and every low position of it gives one row. The row of
`a_little_larger_sample_joins_and_is_shown` names one step at the two places: on the middle of the
surface the turned samples of the two high arms read 0.34 and 0.35 mm and the row named the range
of the readings; on the axis of the repeats both read the same 0.35 mm step, the wall goes from
2.35 to 2.00 mm.

**Why.** The issue's cause, traced: the traced part (4 arms, 8 mm wide, 2 mm wall, 0.4 mm ramp,
three steps of 0.40 mm and arm 0 at 0.25 mm) has no round face, so the axis was the middle of its
surface, and arm 0 low moved that middle by 0.119 mm. The middles of the faces that repeat about
the axis are where the repeats are: on the traced part the refined axis is the origin within 1e-6
at every position of the low arm (the test of `axis.rs`), and the part gives one row, "the same
step is found at 3 places around the pull axis", for arms 1 to 3.

The sweep of CamCraftLabs#1184 was never committed (its PR lists no such file, and the branch
`labs/q1163` is gone), so the 33 narrow parts of the issue cannot be named one by one.
`crates/mold/tests/wall_step_sweep.rs` (ignored) rebuilds the sweep from the written description
(the PR body of CamCraftLabs#1184 and the decision of CamCraftLabs#1163: 6048 parts, 3 to 6 arms,
4 to 40 mm wide, one low arm at each position, two walls, four pairs of heights, two ramps, the low
arm's ramp 0 to 0.2 mm later); the height pairs are our own, the exact ones of CamCraftLabs#1184
are not recoverable. On it, `main` gives 16308 MOLD-WALL-UNIFORM rows and this 15479: 554 parts
with fewer rows, 139 with more (traced below), 5355 the same. Of the narrow parts (4 to 12 mm, the
width of all 33 of the issue), 1354 gave more than one row on `main` and 183 give one row now;
the rest keep their rows for the reasons below. Of the 85 narrow parts with the ramp of the issue
(late 0, ramp 0.4) that were multi-row on `main`, 80 have an arm at exactly the tolerance (below);
of the 5 that do not, 4 give one row now, and the fifth (5 arms, 12 mm wide, 0.45/0.40 mm) keeps
its second row: a genuinely different step, the wall goes from 3.38 to 2.89 mm, as on `main`.

**The 139 parts with more rows than `main`, traced.**

- 32 are not at the tolerance, and every one has the low arm's ramp later (0.1 or 0.2 mm) or a ramp
  of 0.8 mm: the low arm's shelf starts further out, so the sample of the late shelf, turned onto
  the next arm, lands on that arm's ramp (that arm's ramp is not late); the ray hits the ramp,
  `copies::place` reads an honest `Differs`, the step fails, and the merge is blocked by the faces
  of `copies::fits`: one row per arm. `main` hid this: the moved middle landed the samples on the
  shelf by offset luck. The arms of such a part do differ at the measure; whether such arms are one
  step is a question of the rule, and it is noted for the owner in the fix comment, not decided
  here.
- 107 have an arm whose change is exactly the tolerance of its wall (0.30 mm on a 2 mm wall,
  0.40 mm on a 3 mm wall): such an arm is a place or no place by the rounding of the ray, as on
  `main`; the moved axis changes which positions round which way, so some parts gain a row and some
  lose one. The tie of CamCraftLabs#1163 (`TIE_MM`) reads an at-tolerance copy as under it in the
  partial look only; the search of the full patterns is as it was there, and it is as it is here.

**Stored parts.** Every stored part the mold check reads (the 13 of `data/mold/parts`, the 78 of
`data/mold/test-parts` and the 8 of `data/mold/examples`, as `.brep.json`, at pulls +Z, +X and +Y)
keeps every finding it had on `main`: the 297 checks give the same 1170 rule counts. The committed
checks pin them in CI too (`parts.rs`, `step_reader.rs` on the docker lane, `examples_970.rs`,
`make_void.rs`, and the cup of `crates/moldability-plugin/tests/fluted_cup.rs`).

**Dropped.**

- *The tie of the full-pattern search*: an at-tolerance change read as under it, deterministically,
  in `copies::place`. Tried, and dropped: it is beyond this issue (the axis is what the issue
  asks), it changes the recorded scope of CamCraftLabs#1163 ("the search of the full patterns is as
  it was"), and on the sweep it moves 548 parts, every one with an arm at the tolerance: 330 to
  fewer rows and 218 to more, where the axis alone moves 554 to fewer and 139 to more. It stays a
  separate decision for the owner, noted in the fix comment: the rounding of a ray chooses the
  reading of an arm at exactly the tolerance, per position.
- *A global middle estimator* (the centroid of the vertices, the median of the face middles): it
  moves the axis of every part without a round face, including the parts whose faces do not
  repeat, and the mass of a part is not the centre of its turns unless the part is even. The ring
  fit changes only the parts whose repeats place the axis, and keeps the middle when no ring does
  (the test of the plate).
- *Refining the axis of a turned part*: a round face already places the axis, and the rows of the
  cup are pinned (`crates/moldability-plugin/tests/fluted_cup.rs`).

**Cost to change.** `STEADY_MM` (1.0 mm) and the ring acceptance (`copies::COPY_MM`, 0.5 mm) are
our own choices; a tighter ring tolerance would leave more parts on the middle of their surface, a
looser one would place axes that the repeats do not turn about. The axis serves every row of this
rule: a change moves the rows of every part without a round face. The tests of this issue pin the
traced part and the width test; the stored parts keep their findings today, and the fluted cup
test pins the round parts.
