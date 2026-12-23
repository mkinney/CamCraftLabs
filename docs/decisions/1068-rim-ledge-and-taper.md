---
issue: 1068
summary: "MOLD-WALL-VAR keeps a small tapered edge at every spacing by the pair of its skins and the taper next to it, takes the nominal wall as the median of the measures whose skins face each other nearly parallel, and leaves out the height of a rim narrower than the nominal wall while a rim at least as wide as it is a wall of its own"
---

## CamCraftLabs#1068 - small tapered edges at every spacing, and the rims of boxes and cups

Refs CamCraftLabs#1068, found in the triage of CamCraftLabs#1063. The rule is MOLD-WALL-VAR
(`crates/mold/src/wall_var.rs`, the new `wall_var/rim.rs`, and the pair of skins in
`wall_var/solid.rs`).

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

A region behind a taper is a wall at any share (`solid::behind_a_taper`): every ray of the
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
it). No existing `wall_var*` test part changes its answer: the 16 tests of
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
the taper pair, and the chord against the nominal wall -- are single constants of `wall_var/rim.rs`
and `wall_var/solid.rs`; changing one re-runs the sweep of `crates/mold/tests/wall_var_rim.rs`.
The nominal change touches this rule only: `sample::Field::nominal` serves the other rules as
before, so a later change of the nominal for them is separate.
