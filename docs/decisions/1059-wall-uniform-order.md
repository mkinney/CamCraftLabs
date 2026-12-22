---
issue: 1059
summary: "MOLD-WALL-UNIFORM rows stay the same for every order of the triangles and at scale 0.85 to 2: face ids are mapped to their places in the file, the steps of one row are the steps of one feature or of the same step sampled on faces of one kind, and a face of one row stands on two or more steps of its group or a share of them; the medallion of CamCraftLabs#970 keeps the taper of its rim wall as a row of its own, 4 known-answer rows in place of 3"
---

## CamCraftLabs#1059 - the flutes of a cup are one row only for some triangle orders and sizes

Refs CamCraftLabs#1059, found in the triage of CamCraftLabs#977. The files the issue names
(`crates/mold/src/spread.rs`, `data/mold/solidcraft/fluted_cup.brep.json`, the grouping of
MOLD-WALL-UNIFORM) come from CamCraftLabs#977 (`labs/q967`); that branch merged into `main` with
head `1e3eaced`, which already carries the commit that first holds the order and the size do not
split the row, and this branch is based on that head and targets `main`.

**Decided.** Three changes to the rows of MOLD-WALL-UNIFORM, and tests for the issue's two Done
means.

The face ids first. `machinability::geom::Mesh` carries the face id of every triangle
(`Tri::face` is `Face::id`), while `Brep::faces` is kept in the order of the file, and a file may
list its faces in any order. The grouping of CamCraftLabs#977 took the two for one: `ring::copies` matched the
shape of the face at a place with the middles of the faces by id, and the second look of
`refine::on_faces` and the row shapes of `walls::uniform` read `brep.faces` by the ids of the
samples. With the faces of the cup in the reverse order, the copies of the 16 flutes collapsed to
rings of 4 and the flutes lost their row (13 rows, then 23 with the triangles shuffled too). The
new `faceids` module maps every face id to its place in the file, and the three sites use it; the
samples keep their ids, and the rows still report the ids of the faces.

Then the steps of one group. The audit of this issue found the last split: at 0.85 with the
triangles of face 2 or of all faces reversed, the cup gave 3 rows and not 4. The wall between the
flutes and the inner wall across from them is 4.8 mm at the closest at that size, and
`ring::repeats` joined steps by the folded distance alone (a 5 mm reach): with the triangles
reversed the two features came within reach of each other, the steps of one group named all the
faces, and the row gave the larger change (3.96 mm at 0.85), so the flutes' own 1.85 mm was not
shown -- a wall step lost. Two steps of one group now
stand on the faces of one feature: a face of one is a face of the other, or a copy of it under the
turns of the group (`ring::steps_of_one`). The 16 flutes are copies of each other and keep their
row; the cone, the boundary and the torus steps of the inner wall stay one row through the faces
they share; a flute face is no copy of the cone or the torus, so the two features keep their own
rows whatever their distance.

Then the second way of one group. The one-feature rule split the arms of CamCraftLabs#977: four
plates about the axis, each from 2 to 2.4 mm thick over 0.9 mm, where the rule's own samples on the
bottom face of a plate measure the taper as 0.33 mm and the samples of the other rules on the two
faces beside the taper measure all 0.40 mm. The two sample sets are the one taper, but they stand
on faces that no turn of the group carries onto one another, so the one-feature rule kept them
apart and the part gave two rows where the test of #977 asks for one row giving the larger change.
Two steps within reach of each other are one step also when they measure nearly the same change
(`same_change`) on faces of one kind (`repeat::same_kinds`): the faces of one transition are of one
kind -- the bottom face of the plate and the faces beside its taper are all planes -- and the same
transition measures nearly the same thicknesses wherever the samples fall on it. The cup keeps its
four rows at every order and size: its features stand on faces of another kind from one another
(the cone and the torus of the inner wall, the cylinder of the flute, the plane of the edge), and
at 0.85 with the triangles of face 2 reversed the cone and the flute faces come within reach and
measure the same wall to within 0.07 mm -- the change alone would join them, the kind keeps them
apart.

Then the faces within a group. The steps of one group are the steps of every copy of one feature,
so every face of the feature is stood on by many steps of the group. A sample at the border of two
faces measures the step from the wrong face: at 0.85 with the triangles of each face shuffled, one
cone sample paired with a torus sample joined the 35-step torus group, and the row of 36 places
gained the cone face. A face of a group stays when it stands on two or more steps of the group, or
on at least `STOOD_SHARE` (a quarter) of the steps of its most stood-on face; the most stood-on
face always stays, so a group never loses all its faces. The two steps separate the stray from the
faces of a feature: the stray cone face stood on the single step that joined the group, a share of
0.014 of the 69 steps of its group, while the inner wall of the cup stands on the torus with a
face of 122 to 302 steps against the near 5000 of the other face of the row (a share of 0.02 to
0.05, below the quarter, so a share alone would drop a face of a row the reviews require), and the
faces of every copy stay, they stand on steps near equally often.

The tests pin the issue's Done means: the reversals of the earlier fix, plus the triangles of
every face shuffled (four seeds), the faces reversed, and the faces and triangles shuffled together
give the faces of every row of the stored cup; the cup gives the same rows at 0.95, 1.1, 1.25 and
1.9 as at the sizes the reviews already tried, from 0.85 to 2; and the reversals of the audit
(face 2, all faces) and the shuffled orders hold at 0.85, 1.75 and 2, the sizes where the reviews
of CamCraftLabs#977 found a split and the audit found the merge. `repeat::stood`,
`ring::steps_of_one` and `repeat::same_kinds` have unit tests of their own, and the arms test of
#977 pins the second way from the other side: it gave two rows without it.

**Why.** The issue's own reproduction (reverse `faces[62].triangles`, `mold check --pull +z
--parting 1.3`) gave 24 rows at the head the triage ran; at `83ed3f78` the reversals give the
stored 4 rows, but the order of the faces and shuffles of both still split them, one shuffled order
at 0.85 moved a face into the torus row, and the audit's reversals at 0.85 joined the flutes to
the inner wall. The three causes above are the whole of it on the cup: with them fixed, the 132
cases -- 11 orders at the 12 sizes from 0.85 to 2, as many as the audit ran -- the 12 orders at the
stored size and the 12 sizes at the stored order give the faces of every row.

The probe of the stored parts: the 165 stored B-reps, pull +Z, give 858 rows with no error; 159
parts keep every row of the stack base `1e3eaced`, and six parts give one more row each. The six
are the one-feature rule doing its work on stored data, not a loss. The five `floor_*` test parts:
the base joined the steps of the bottom face (face 2, the 36-place row) with the steps of the top
and the pocket floor (faces 0, 1, 3) by the folded distance alone and reported one distance
(5.98 mm), hiding the other (7.3 to 8.2 mm); the fix keeps the verified 36-place row of the bottom
face and gives the top and pocket steps their own row with their own distance -- the cup's
over-merge on a small part. `draft-tormach.halves`: the base's joined row `[0, 14, 20, 21, 44, 48]`
reported 30.37 to 5.97 mm as a repeat of 36 places, but the steps of faces 20 and 44 that gave
that change failed the every-copy test and are single-place steps; the fix keeps the two verified
rows (`[0, 14]` and `[21, 48]`, 36 places each) and the unverified steps stay in the rest rows
that subsume them with a steeper change (`[0, 14, 20, 46, 48]` reports 49.10 to 9.76 mm). No wall
step is lost: the steps of the changed parts are the same multiset as the base (6960 and 1351),
every step is in exactly one group, and every group is a row. The faces and the counts of the new
rows hold under the audit's reversals and the shuffles; the millimetres of a row drift with the
order of the triangles as they do on the base (the sampling is sequential, under Dropped).

The example parts of CamCraftLabs#970 were little of the probe's corpus (of `data/mold/examples`, the probe ran `bottle-shape` alone), and the merge of CamCraftLabs#1009
into `main` after this branch began brought the `examples_970` test with it: rebased on that `main`, the test caught the medallion. Its stored `MOLD-WALL-UNIFORM` count, 3, was written
under the distance-only join the audit of this issue faults: the taper of the rim wall along
the fillet of the rim (face 2, 3.02 to 2.44 mm over 1.71 mm) came within reach of the step at
the inner edge of the rim (faces 1 and 3, 6.00 to 4.00 mm), and the joined row reported the
larger change and named all the faces -- the taper was not shown, the same loss of a wall step
as the cup's. The join rule of this fix keeps the taper its own row, and the medallion gives 4
rows; `data/mold/examples/expected.json` and `docs/mold-examples.md` are updated from 3 to 4.
This is a change of a stored known answer: the docs hold the process mapping a proposal until a
person or a second reviewer has compared it with the table of CamCraftLabs#970, so the change is
flagged for the owner on the issue and in the PR rather than taken as settled.

**Dropped.** Sampling that does not depend on the order of the triangles at all: the greedy thinning
of `samples_spread` is sequential, and a rotation-invariant total order of the triangles does not
exist on a symmetric part (the 16 flutes are related by turns), so the samples stay order-bound and
the reported millimetres of a row move with the order (the tests of CamCraftLabs#977 compare the faces for the
orders and the sizes, and the text for the moves and turns, which keep the samples). The middles of
the faces as the places of the grouping (the issue's own trial): the middle of a face that goes
round the axis stands on the axis, where the angle says nothing, and the cup has no step outside
the rows of CamCraftLabs#977, so the trial would only move the places of the rows that are already right.
The audit's own suggestion for the merge, not to join steps whose faces look in opposite directions:
on the cup the normals of the joining pairs are indeed opposite (a dot of -0.8 to -1.0, the outer
wall and the bore look away from each other), but the flutes across from each other are opposite
too -- their outward normals are antiparallel at 180 degrees, and they fold to the same place --
so a normal rule would split the flutes' own row. The arms of #977 are opposite throughout as
well (a dot of -1 between the bottom face and the faces beside the taper), so the rule would split
#977's own row too; and not every joining pair of the cup is opposite (the bottom and the cone give
a dot from -0.92 to +0.94 at 0.85 with face 2 reversed), so it would join what the audit wants
apart. The face-copy rule separates the two features and keeps every copy of one feature. The walls themselves as the mark of the same step -- the thinner and the thicker of the two steps
within the tolerance of the every-copy test: at 0.85 with the triangles of face 2 reversed the cone
and the flute faces stand 4.99 mm apart and measure the same wall to within 0.07 mm, the same cup
wall at that place seen from the bore and from the groove, so the wall rule would join the two
features as the distance alone does.
The same id and place mapping in the other rules
(`corner_out`, `draft`, `gussets` and the rest read `brep.faces` by the ids of the mesh too): every
stored B-rep lists its faces in id order, so the confusion is latent there, and the issue names
this rule; it is worth a follow-up of its own.

**Cost to change.** The one-feature rule is one filter in `ring::repeats` (`steps_of_one`), and
the faces it asks about are collected once per group count: `repeat::closes` holds the faces each
face turns into and `repeat::turned_from` the faces that turn into each face, so the filter and
the gate of the failed steps ask the sets at a glance. Without them the gate tried the turns of
the group for every pair of a failed step, a place and a step of the group: one check of the
10-face `floor_thin` part took minutes and a larger part never finished. The `STOOD_SHARE` and
the two-steps rule are one filter in `repeat::stood`; the mapping is one module (`faceids`) called
from three sites. Undoing any of them restores the earlier rows; the tests of
the orders and the sizes fail with them. The second way asks the kind of the faces of two steps:
`repeat::same_kinds` looks them up in the map of `faceids`, one lookup per face of the two steps;
the probe of the stored parts gives the same rows with and without it, its work being the arms of
#977, which give two rows without it and fail their test. The one-feature rule keeps two features apart only when
their faces are not copies of each other: a step that stands on one face of each of two features
near each other joins both (none stands on the cup). The two-steps rule has one limit: a family of
congruent copies with more than 4:1 count asymmetry whose minority face stands on exactly one step
would lose that face; the copies of a feature are congruent by construction, so the counts of one
group are near equal, and the single-step face is the stray of the issue.
