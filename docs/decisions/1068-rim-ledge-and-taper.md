---
issue: 1068
summary: "MOLD-WALL-VAR keeps a small tapered edge at every spacing by the pair of its skins and the taper that joins it to the thinner wall, takes the nominal wall as the median of the measures whose skins face each other nearly parallel, and leaves out the height of a rim narrower than the nominal wall while a rim at least as wide as it, or a thin flange more than 1.5 times as wide as it is thick, is a wall of its own"
---

## CamCraftLabs#1068 - small tapered edges at every spacing, and the rims of boxes and cups

Refs CamCraftLabs#1068, found in the triage of CamCraftLabs#1063. The rule is MOLD-WALL-VAR
(`crates/mold/src/wall_var.rs`, the new `wall_var/rim.rs`, and the pair of skins in
`wall_var/solid.rs`).

**Changed by the join with CamCraftLabs#1053** (`1053-wall-var-narrow-edge.md`): the 5 % share is
taken of all measures, the heights of rims and ledges too, so `deep_hole` gives nothing again and
`three_setups` loses its finding at 2 mm (8.00 to 22.00 mm, lengths through a solid block); the pair
of skins is in `wall_var/taper.rs` now.

**Decided.** Four changes to the main walls of the rule, and the written rule for the rims.

The nominal wall of this rule is the median of the wall measures whose two skins face each other
nearly parallel across the pull (`rim::nominal`: the sample normal and the normal where its ray
meets the surface within about 14 degrees of opposite, the same `PARALLEL` share the regions use).
The measures of a taper transition are left out: a ray from a taper meets the face across at an
angle and carries every thickness of the taper, which pulled the median of the whole field off the
wall the part is built of (the narrow 1.05 mm edge of the issue measured 0.74 mm at 1 mm samples
instead of 0.70 mm). `sample::Field::nominal` is not changed: the other rules keep the median of
the whole field.

A measure is the height of a rim or a ledge, and is left out of the wall list, when its face runs
across the pull (its normal within about 18 degrees of the pull axis, `ACROSS`), one of the two
skins of the measure is narrower than the nominal wall -- the least chord of the face through the
point, over twelve directions in the face -- and stands out of the part, and either the measure is
thinner than the nominal wall or no taper leads the region up from the wall it belongs to. A face
stands out when the part ends past one end of that least chord: a point just past the end, a
quarter of the measure (or of the chord, if less) into the part, is outside it (`rim::stands_out`,
one ray from the point). A rim's face ends at the rim's outer side. The floor of a blind hole, a
pocket or a groove is narrow too, but the part goes on past its edges under the walls round it, so
its measure is a wall: without this test the first form of the rule lost main's finding on the
core-pin block `pin_blind_deep` (2.00 mm under a 4 mm hole, 6 mm walls), on `rounded_box_hole`,
`blind-pocket` and, at 2 mm, on `floor_costly`, `floor_limit`, `floor_note` and `floor_thin`
(`the_floor_of_a_blind_hole_is_a_wall` in `wall_var_rim.rs`). A rim at least as wide as the nominal wall
is a wall of its own, a shelf the part stands on, and is not a ledge: the issue asked from which
width a rim is a wall of its own, and the answer is the nominal wall itself, compared with the
least chord. The chord of a line through the point is the piece of the line the face covers there,
not the union of all its pieces: a face with a hole -- the underside of a cup's bead -- has its far
side in another piece, and the hole keeps the two apart, so the width of the ring is the ring's own
band. Near the grazing corner of a wide flat face the corner direction gives a short chord, and the
samples within it are left out too: they are edge samples, left out in the same spirit as the
stray share trimmed at the ends of every range.

A region behind a taper is a wall at any share (`taper::behind_a_taper`): every ray of the
sample's face meets the face across at this one thickness within `LIKE_MOST`, so the two skins face
each other across a wall of it, and a leaning face -- a taper whose own rays are too angled for the
wall list -- next to the sample's face, sharing an edge with it (an edge of the B-rep, or two
vertices of the mesh), carries a ray of about the same thickness back to the skin the region's rays
meet. The pair is the wall; the taper says the region is the end of the wall it rises from, not a
length through a solid part. A taper elsewhere on the part leads no wall up to the face and
certifies nothing: in the review at 1a49ec17
(https://github.com/mkinney/CamCraftLabs/pull/1080#issuecomment-7984327406) a taper 30 mm away
made the height of a lip a wall (50 %, 2 to 3 mm, on a 2 mm plate); with the edge it gives nothing,
as main does (`a_taper_far_away_does_not_make_a_lip_a_wall` in `wall_var_edge.rs`). The region needs no area share then: the pair of its skins and the taper are
the evidence, not its area. This is what keeps the small tapered edge of the issue at every
spacing, and the edge that falls into groups each under the 5 % share at 0.25 mm.

The taper must join the land to the wall it rises from (the reviews at fd60e8eb,
https://github.com/mkinney/CamCraftLabs/pull/1080#issuecomment-7991158770 and
https://github.com/mkinney/CamCraftLabs/pull/1080#issuecomment-7990591789): a face other than the land that shares an edge with the taper carries a wall to the same face
across, thinner than the land's measure (`Pairs::joins`). A bevel on the outside of a lip that
slopes away from it to the end of the part joins it to no thinner wall and does not count
(`a_bevel_that_slopes_away_from_a_lip_does_not_make_it_a_wall`). Without this, the taper test
also passed on the beads and rims of `cup`, `cup-down`, `cup966`, `fluted-cup`, `fluted_cup`,
`draft-tormach.halves`, `rubber_grommet_2_5x`, `keychain` and `sheet_holes_ok`, 49 stored-part
runs that main reports nothing on, or less. The taper is looked for from both skins of the
measure: the skin under a tapered edge has the land as its far face, and its measures were all
left out as ledges, so a 45 degree taper from 5 to 6 mm with a 4 mm land fell under the 5 % share
and lost main's 20.0 % (`a_steep_tapered_edge_is_a_wall`). There, and only in the ledge test, a
taper too steep for a wall measure counts by its lean alone (a face neither along the pull, nor
across it); in the region test it would add findings on `keychain`. The region kept at any share
must reach the end of the part: for most of its samples behind a taper the land's narrowest chord
ends at the end of the part. A pad or a ridge with sloped sides in the middle of a plate is the
end of no wall and keeps the 5 % share, as on main (`a_pad_with_sloped_sides_is_no_main_wall`).
All the width and thickness comparisons of the rims and tapers allow one tolerance, 0.001 mm
(`SAME_LENGTH`): a rim exactly as wide as the nominal wall is a wall of its own, as the rule says
(`a_rim_exactly_as_wide_as_the_wall_is_a_wall_of_its_own`; its least chord came out a hair under
2 mm and the 25.0 % of main was lost).

The rule works on skins, not on faces (`wall_var/skin.rs`; the review at 1c085261,
https://github.com/mkinney/CamCraftLabs/pull/1080#issuecomment-7994505918): faces that share an edge and
lie in one plane are one skin, so a taper, a land or a plate that the CAD system cut into several
faces gives the same answer as the uncut one. The taper may also reach the thinner wall over more
leaning skins (a taper of two slopes, a rounding at its foot). The thinner wall must be a wall: its
inside ball passes `Field::wall`, and it is not itself a narrow end of the part (narrower than the
nominal wall and standing out). A short flat after a bevel is such an end, and certifies no lip. The
twelve width directions start at the nearest edge of the skin's outline and not at an axis, so the
width of a band is exact and does not change when the part is turned. In the ledge test a taper too
gentle to lean (under about 14 degrees) counts too, when its own measures rise to the land's: an 11
degree taper from 2 to 2.4 mm with a 1 mm land had lost main's 20.0 %
(`a_gentle_taper_to_a_narrow_edge_keeps_the_edge`). Against the head of that review, no answer
changes on the stored parts of `data` (1,062 runs), and of 864 runs on stepped and tapered plates
only the three of that taper change, back to main's text; no plate run loses a finding of main.

**The ruling at 1c085261** (https://github.com/mkinney/CamCraftLabs/pull/1080#issuecomment-7995928970)
changed four points.

1. The taper is the run of sloped skins reached from the land over shared edges (`Skins::slope_run`),
   so a rounding between the taper and the land, or at the foot, does not cut it off. A skin is sloped
   when one of its mesh triangles has |normal . pull| between `ALONG` (0.25) and 0.97: the mesh
   decides, because a small rounding may have no sample that says so. Any skin of the run may carry
   the ray of the land's thickness, and any may touch the thinner wall
   (`a_taper_with_rounded_ends_leads_to_a_main_wall`).
2. The wall that the taper joins must be thinner than the land by more than `LIKE_MOST` (10 %). A flat
   after a bevel, about as thick as the lip, is no such wall
   (`a_bevel_and_a_flat_do_not_make_a_lip_a_wall`).
3. When the measure is thinner than the nominal wall, a skin counts as narrow only if it is also at
   most 1.5 times as wide as the measure is high (`rim::FLANGE`). A flange 1 mm thick and 2.5 mm wide
   on a 3 mm wall is a wall, and gives main's 66.7 % again (`a_flat_thin_flange_is_a_wall`). **The 1.5
   is our own choice**, proposed by the ruling, with no source: the flattest rim of the sweep is 1.6 x
   1.2 mm, 1.33 times. The owner or a reviewer can change it.
4. The text of the finding says that the least area of 5 % does not hold for the end of a wall behind
   a taper.

Still open, in CamCraftLabs#1100: the width is read per skin, so a land that goes on past a
small bevel, and a wide lip with a bevel, can still get another answer than on main.

**Why.** The issue's three Done means. Items 1 and 2 give the same finding at 1, 0.5 and 0.25 mm
(`a_small_tapered_edge_is_a_wall_at_every_spacing` and
`a_narrow_edge_in_several_groups_is_a_wall_at_every_spacing` in
`crates/mold/tests/wall_var_edge.rs`, the issue's own profiles): 50.0 % (0.50 to 0.75 mm) and
50.0 % (0.70 to 1.05 mm) for pp, abs and pa66-gf. Item 3 has its written rule above, with the box
and cup tests (`crates/mold/tests/wall_var_rim.rs`). Their meshes are checked closed when they are
built (`tests/rim_parts`: every edge met once the other way, the triangles turned to the face,
the enclosed volume the part's own); the first test meshes had inverted and overlapping triangles
and holes (the same review). On the closed meshes the issue's example box 45 x 45 x 15, wall 3.3,
floor 5, rim 1.4 wide and 2.45 high gives 36.2 % (3.30 to 5.00 mm, nominal wall 4.70 mm) at 2, 1,
0.5 and 0.25 mm, where main gives 54.3 % (2.45 to 5.00 mm) at 1 mm and finer. The nominal is the
median wall measure, on main as here: the floor has more samples than the walls, so the median
lands on the rim-and-wall measure between them; the 51.5 % (nominal 3.30 mm) of the first test
mesh came from its faults, not from the rule. A cup with a 1.2 mm bead 1.95 mm high gives
nothing at every spacing. The sweep of 81 rimmed boxes and 48 cups (pp and abs; 2, 1 and 0.5 mm;
774 runs, closed meshes) counts the runs whose range ends outside the wall and the floor: 385 wrong
on main, 0 on this rule. On the stored parts of `data/mold` (127 parts at 2, 1 and 0.5 mm, 381
runs, pp) only `grooved-ring` loses main's finding (63.3 %, 11.00 to 30.00 mm): a solid bar 30 mm
high whose 11 mm is the height of the flange below its groove and whose 30 mm is the bar's whole
length, no wall of a plastic part (CamCraftLabs#1068 lists it as such; `MOLD-WALL` still reports
it). Over every stored part of `data` (177 parts, pp and abs, 2, 1 and 0.5 mm, 1,062 runs; the
review at fd60e8eb) the rule also loses main's finding on `clean`, a solid machining block 60 x 40 x 20 with
pockets, at pp (13.0 %, 10.00 to 12.00 mm, against the 12.5 % limit; the nominal of this rule is
a little over main's 15.43 mm, so the ratio falls under the limit), and the solid block
`deep_hole` gets 40.2 % (6.00 to 18.07 mm, nominal 30 mm) at 1 and 0.5 mm: both are lengths
through a solid block, not walls of a plastic part, and are left for the review. Taking the 5 %
share of all measures, ledges included, takes `deep_hole` back to nothing but loses main's
finding on `three_setups` at 2 mm, so it is not done. No existing `wall_var*` test part changes
its answer: the 16 tests of
`crates/mold/tests/wall_var.rs` pass, among them the 8-to-12 mm tapered plate at 29.7 % and the
thick edge behind a taper in `wall_var_edge.rs`.

**Dropped.** The approach of CamCraftLabs#1063 -- adding the pair-measured samples to the wall
list and redefining the region by the ball share -- is not taken: that branch is blocked on its own
triage (the short thick ends and the rims of #1063), and this rule keeps main's answer for every
ball-measured sample; the pair and the taper only certify a region, and the rim rule only leaves
samples out. `solid::is_wall` and `filled_beside` are not changed. A mode-based or area-weighted
nominal was not chosen: the median is already the outlier-quiet statistic, and the parallel filter
is the smallest change that keeps the taper transition out of it. Leaving the rim-and-wall measure
(4.70 mm on the issue's box) out of the nominal was also dropped: it is a real material thickness
at the height of the rim, and the nominal text lands on it on the issue's box -- it lies between
the wall and the floor, so the ends of the range, the issue's criterion, do not move; main gives
the same nominal on the closed mesh.

**Cost to change.** The shares -- `ACROSS` (0.95), the twelve width directions, `LIKE_MOST` for
the taper pair, the chord against the nominal wall, and `FLANGE` (1.5) -- are single constants of `wall_var/rim.rs`
and `wall_var/solid.rs`; changing one re-runs the sweep of `crates/mold/tests/wall_var_rim.rs`.
The nominal change touches this rule only: `sample::Field::nominal` serves the other rules as
before, so a later change of the nominal for them is separate.
