---
issue: 1068
summary: "MOLD-WALL-VAR keeps a small tapered edge at every spacing by the pair of its skins and the taper behind it, takes the nominal wall as the median of the measures whose skins face each other nearly parallel, and leaves out the height of a rim narrower than the nominal wall while a rim at least as wide as it is a wall of its own"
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
across the pull (its normal within about 18 degrees of the pull axis, `ACROSS`), the two skins of
the measure are narrower than the nominal wall -- the least chord of either face through the point,
over twelve directions in the face -- and either the measure is thinner than the nominal wall or no
taper leads the region up from the wall it belongs to. A rim at least as wide as the nominal wall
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
wall list -- carries a ray of about the same thickness back to the skin the region's rays meet. The
pair is the wall; the taper says the region is the end of the wall it rises from, not a length
through a solid part. The region needs no area share then: the pair of its skins and the taper are
the evidence, not its area. This is what keeps the small tapered edge of the issue at every
spacing, and the edge that falls into groups each under the 5 % share at 0.25 mm.

**Why.** The issue's three Done means. Items 1 and 2 give the same finding at 1, 0.5 and 0.25 mm
(`a_small_tapered_edge_is_a_wall_at_every_spacing` and
`a_narrow_edge_in_several_groups_is_a_wall_at_every_spacing` in
`crates/mold/tests/wall_var_edge.rs`, the issue's own profiles): 50.0 % (0.50 to 0.75 mm) and
50.0 % (0.70 to 1.05 mm) for pp, abs and pa66-gf. Item 3 has its written rule above, with the box
and cup tests (`crates/mold/tests/wall_var_rim.rs`): the issue's example box 45 x 45 x 15, wall
3.3, floor 5, rim 1.4 wide and 2.45 high gives 51.5 % (3.30 to 5.00 mm) at 2 mm where main gave
77.3 % (2.45 to 5.00 mm), and the ends stay the wall and the floor at 1, 0.5 and 0.25 mm; a cup
with a 1.2 mm bead 1.95 mm high gives nothing where main gave 30.1 % (1.50 to 1.95 mm) at every
spacing. The sweep of rimmed boxes and cups counts the runs whose range ends outside the wall and
the floor. No existing `wall_var*` test part changes its answer: the 16 tests of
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
at the height of the rim, and at fine samples the nominal text may land on it -- it lies between
the wall and the floor, so the ends of the range, the issue's criterion, do not move; main wobbles
the same way.

**Cost to change.** The shares -- `ACROSS` (0.95), the twelve width directions, `LIKE_MOST` for
the taper pair, and the chord against the nominal wall -- are single constants of `wall_var/rim.rs`
and `wall_var/solid.rs`; changing one re-runs the sweep of `crates/mold/tests/wall_var_rim.rs`.
The nominal change touches this rule only: `sample::Field::nominal` serves the other rules as
before, so a later change of the nominal for them is separate.
