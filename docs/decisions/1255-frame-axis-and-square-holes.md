---
issue: 1255
summary: "The part's frame keeps the axis of a shape whose sides lean further than a draft, and a hole square to a second block direction of the part is not at an odd angle"
---

## CamCraftLabs#1255 - The frame keeps the axis, and a hole square to the part is not odd

**Decided.** Two bounds of the part frame and of the odd-angle rule changed. In `midways`
(`crates/machinability/src/frame.rs`), two sides count as a midway while their normals lie within
90 degrees of facing apart, where before they had to lean at most `MAX_DEG` (15 degrees) each; the
midway is the bisector of the two sides, turned to within 90 degrees of the X axis of the file
instead of folded to within 45. In `angles::check`, a hole whose axis is within `ALIGN_DEG` (0.5
degrees) of the normal of one of the new `Brep::square_walls` (`crates/machinability/src/frame.rs`)
gets no MACH-ODD-ANGLE; the check compares in the directions of the file, so a turn cannot change
it. Such a wall is upright, bounds the part, and belongs to a block direction as good as the one
the frame follows: another outer wall lies opposite or square to it, and

- where two walls of that direction lie opposite each other, they share at least 0.75 of the area
  that the best two walls of the frame share (`PAIR_SHARE`);
- where no two face apart, its walls together have at least 0.7 of the area of the walls along the
  frame (`LEG_SHARE`);
- where two face apart but lie past each other (or share less than the 3 mm a vise needs), it is not
  as good, whatever their size.

The areas are those of the box round a wall, so the hole itself takes nothing away. All the faces of
a side count together, so an open slot does not split a side into two small ones; the width of the
slot itself is still taken from the side. On a plate thinner than a vise needs, the walls compare by
their length.

**Why.** Both are the faults CamCraftLabs#1255 names, now that the part frame of CamCraftLabs#1217
is merged. The kite of the issue has sides that lean 18.0 degrees off its long axis, further than
the 15 degrees a draft may lean: the old bound never tried the pair of its long sides, the frame
followed one of the sides, and the plate showed three notes (42.4, 36.0 and 11.6 degrees) instead
of the two 18.0 degree angles it shows straight. Folding the bisector to within 45 degrees hid the
axis of a kite turned past 45 degrees (`fold` turns 73 degrees into -17) and `is_middle` then
looked for the wrong mirror, so the normalisation keeps the whole turn of the bisector, a line:
the frame tests at every half degree from -44.5 to 44.5 still pass, and the taper's bisector is
the turn itself. For the holes, the part's frame follows what a vise can close on, and that is
right: the gusset is held on its long side and the cut (the issue calls the hold a gain over the
old axes), and a regular hexagon or octagon has every pair of flats equal, so the hole's own area,
taken from its own flat, lets another pair decide the direction. But a hole drilled square into a
side of the part is square to the part itself: the gusset's hole (45.0 degrees), the chamfered, two-point
and pointed plates' holes (45.0), the hexagon (30.0) and the octagon (45.0) all carried a false
MACH-ODD-ANGLE from the frame, and the tests of this PR show none at every turn. The whole rating
of the three snap-root parts and of the hexagon plate is now the same at every turn, which the
earlier PR of this issue could only promise for its two rules. The straight answers of the stored
parts do not change: the suites that pin them (`expected.json`, the score table, the cards) pass
unchanged, and the whole machinability suite passes on this branch. One test of the suite, the
translations check, was already failing on `main` when this work began: the ko locale lacked eight
texts of CamCraftLabs#1290 and #1291. The texts arrived on `main` under CamCraftLabs#1106 while
this branch ran, and the merge of `main` carries them, so the suite is green here.

A corner cut is an outer wall too, and a hole square to it does need the part tilted, so "square to
any outer wall" was too wide: it hid a true finding on a plate with one cut, with a cut at 20
degrees and with four cuts. One cut has no partner. Several cuts have, so they are compared with the
sides. In the shapes the issue names, the sides share 0.94 of the area or more (`two_points(24, 60)`
and `chamfered(60, 60, 18)`; the flats of a polygon are equal). The four cuts of a 100 x 80 plate
share 0.24 of it at 20 mm and 0.42 at 25 mm, and those of a 100 x 100 plate 0.47 at 20 mm. The legs
of a gusset face nothing, so all the walls count: the legs of a 60 mm gusset have 0.71 of the area
of the long side and the cut together at a cut of 20 mm, and more at a smaller one. Two cuts beside
each other on the 100 x 80 plate have 0.27 at 25 mm and 0.54 at 39 mm.

That last bound is for the legs of a gusset, and it must not judge the four cuts of a long plate.
There the opposite cuts lie past each other, and all four together reach 0.73 of the sides on a
200 x 100 plate with cuts of 38 mm, although each cut is less than half as long as the sides that
hold the plate. So walls that face apart and miss each other never count as good.

**What it can hide, and what it still reports.** A plate and its corner cuts pass into each other
without a step: a square plate with two large opposite cuts is the plate with two points. So a hole
in a cut that is nearly as large as the sides gets no note, and the bounds decide where. A slot in
the sides can move a plate over the bound: 100 x 100 with four cuts of 25 mm keeps the note, and
loses it with a slot 4 mm wide in all four sides (0.77). Two cuts
that meet in a 90 degree point are such cuts: a plate 100 wide with a point and side walls up to
about 50 mm long gets no note for a hole square to a side of the point, also where it is clearly
held on its side walls. With short side walls the same outline is a gusset with its two tips cut
off, held on its long side, and there the silence is right; the walls alone do not tell them apart.
The other way, a gusset with its two tips cut off square has two small walls that face its legs; these
share little area, so a hole in its leg can keep the note. So can one in a gusset whose cut is more
than a third of the leg. A regular polygon with an odd number of flats has no wall opposite or
square to a flat, so a hole square to a flat keeps the note, as before this change. A hole square to a side with a draft
keeps its note also: the wall is not upright, so the hole points up or down by the draft.

**Dropped.** Skipping a hole square to any outer wall, or to any wall with a partner: see above.
Turning the frame back to the legs of the gusset or to another pair of flats of the
polygons: the hold the frame found is the one a vise would use, the issue accepts it, and changing
it would move the hold and the score of parts that are right today. Letting the hole's area not
count towards the flat it is drilled into, so the frame tie-break stays as if the hole were not
there: the tie-break already decides the same way at every turn, and the fault was the measuring,
not the direction. Reporting the squareness for faces as well as hole axes: the faces of these
parts that lie at 30 or 45 degrees from the frame are standard cutter angles and carry no note
already, and a face of the part at a true odd angle is the part's own odd angle to report. A
looser or tighter squareness than `ALIGN_DEG`: 0.5 degrees is this file's own bound for square to
an axis, and the holes are built square to the wall to a rounding error.

**Cost to change.** The 90 degree bound and the whole-turn normalisation are two lines in
`midways`; the hole check is one `any` over `square_walls`, whose two bounds are constants. A
different bound (pairs within 60 degrees, say) is a one-line change, and `is_middle`, the mirror
check, is the real guard against a wrong axis. The tests `the_kite_is_measured_from_its_axis_at_
every_turn`, `a_large_chamfer_on_a_gusset_keeps_its_hole_and_slot`,
`the_plates_with_45_degree_sides_keep_their_hole_and_slot`,
`a_polygon_hole_square_to_its_flat_gets_no_odd_angle` and
`a_hole_square_to_a_corner_cut_keeps_its_odd_angle` are the guard.
