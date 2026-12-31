---
issue: 1099
summary: "a short thick end at the end of a part is the thick end of the wall it rises from: the pair of its skins and the step that joins it to the thinner wall are the evidence of MOLD-WALL-VAR, at any share, as the land behind a taper is; the rim rule of CamCraftLabs#1068 keeps leaving out the rims and ledges it was written for"
---

## CamCraftLabs#1099 - the short thick end at the end of a bar is a wall

Refs CamCraftLabs#1099, item 3 of its Done means (items 1 and 2 were settled by
CamCraftLabs#1115 and the join with CamCraftLabs#1063, and kept by
CamCraftLabs#1447). The rule is MOLD-WALL-VAR (`crates/mold/src/wall_var.rs`,
`wall_var/rim.rs`, `wall_var/taper.rs`, `wall_var/regions.rs`).

**Decided.** A measure that is the thick end of a step at the end of the part is a wall of the
part, at any share, with no ball in it. Four changes:

- **`rim::step_end`**: the pair of the measure's two skins carries this one thickness across
  (every ray meets the skin across within `LIKE_MOST` of it, the window of `taper::led`); the
  wall goes on past one side of the end's skin only (`rim::one_side_goes_on`): past the three
  others, at 16 places along each and 0.1 of the thickness out (`DRAFT`), nothing of the part is
  level with the end, from its skin to the skin across; that skin is about as wide
  across as it is long -- its two chords over `Skins::across_widths` are within `BAR_END` (3) of
  each other, so the end is the end of a bar and not a rim or a lip running across the end of a
  wide part; and a skin beside that end joins it to a wall a little thinner -- another skin beside
  the joining one, of the pair's other skin, whose thinnest wall across the pair is between
  `(1 - RISE_MOST)` (0.6) and `(1 - LIKE_MOST)` (0.9) of the measure, and the end's own face is
  no wider than that wall's face (`END_AREA`, 1). The step says the region is the thick end of the
  wall it rises from, as a taper says the land behind it is; the pair and the step are the
  evidence, not the number of samples on the end.
- **`bar::without_widths`**: the height of an end behind an upright step is no width of a bar, also
  where the end is higher than the bar is wide, as long as the bar is wider, by more than `LIKE_MOST`,
  than the wall that the end rises from is thick (`Region::steps`). A narrower bar keeps its width for
  a wall, so a step in its height gives nothing, as a taper gives nothing there (`wall_var_join.rs`,
  review of CamCraftLabs#1063); the land behind a taper keeps its own rule (`bar::lands`). How long
  the end is, from the step up to it (`Region::risers`), is no wall thinner than the one it rises from.
- **`rim::is_ledge`**: its second clause -- no taper leads the region up from the wall it belongs
  to -- no longer leaves out a step end. The first clause (a measure thinner than the nominal
  wall) is unchanged, so the rims and ledges of CamCraftLabs#1068 stay out.
- **`regions::regions_by`**: a step-end measure is kept out of the rim split, and a region of
  nothing but step ends is a wall at any share, as the land behind a taper at an end of the part
  is (CamCraftLabs#1068). The ball tests of `solid::is_wall_earlier` cannot certify such an end:
  no ball fills it (see Why).

**Why.** The part of item 3, a bar 1.9 mm thick with an end 1.6 mm long and 2.6 mm thick: the
issue's Done means asks 1.90 to 2.60 mm at 1 mm. `main` before CamCraftLabs#1068 gave 1.60 to
1.90 mm -- the length of the end as a wall, which is wrong. The rim rule of #1068 then gave
nothing at all (CamCraftLabs#1447 pinned that and left the decision here): the end's top skin is
narrower than the nominal wall and stands out, so its measure is the height of a rim, and no taper
leads it up. But the end is not a rim: it is the end of the part, and the step from the 1.9 wall
to the 2.6 end is the same evidence a taper is for the land behind it -- the pair of skins says
the thickness, the step says the region belongs to the wall it rises from. A raised section in
the middle of a bar joins a thinner wall across a step as well, so the step alone does not say
that the part ends there: the wall goes on past two sides of such a section, and
`one_side_goes_on` leaves it out (review of CamCraftLabs#1572 at ad0a5c5e; a loop over lengths,
heights, widths and the rest of the bar in `wall_var_bar_end.rs`). The sides are those of the whole
skin, since a chord may stop at a hole.

No ball can certify this end: it is 1.6 mm long and 2.6 mm thick, and a ball that fills 2.6 needs
2.34 mm across (`solid::FILLS`), which does not fit in 1.6 mm -- so `fills`, `fills_the_end` and
`filled_beside` all fail, and the share of its measures is under the 5 % pad at every spacing (3
of 248 samples at 1 mm, 46 of 1500 at 0.25 mm). The any-share escape is the one the taper rule
already made for exactly this reason.

The joining window and the area comparison are what keep the tests of the rim rule green. The
notches of the foot ring of CamCraftLabs#1365 (`notches_in_the_ring_do_not_make_it_a_wall`) put
two samples of the ring bottom at 2.7 mm over a floor 1.5 mm thick: the floor's share 0.56 is
under the window, and `RISE_MOST` leaves them out. The top of a block with a deep hole
(`wall_var_round::a_small_hole_does_not_make_a_wide_face_narrow`) reaches the land under the hole
through the hole wall at a fifth of the thickness over it: `RISE_MOST` and `END_AREA` leave it
out. The floor of a notch in the side of a solid part (`wall_var_round::the_floor_of_a_notch_is_a_wall`)
is the hard one: its chain reaches a wall at 22 mm under the 30 mm over it, a share 0.73 the part
of item 3 has too (1.9 of 2.6, 0.73), so no share can tell them apart. The areas do: the notch
floor's face is some 64 mm^2 against the 2336 mm^2 of the face over it, while item 3's end face is
5.76 mm^2 against the 57.6 mm^2 of the wall it rises from -- a true thick end is a local
thickening of the wall, a false one is the part's own face with a pocket or a hole in it, and
`END_AREA` draws that line. The small step of item 2 (a wall at 0.93 of the end) and even bars
stay out through the pre-existing `LIKE_MOST` upper bound of the window; the window admits ends
1.11 to 1.67 times as thick as the wall they rise from, the bars of the tests of CamCraftLabs#1063
and #1115 are 1.2 to 1.5, item 3 is 1.37, and the foot ring at 1.8 is out.

The `BAR_END` share is what keeps the rim rule of CamCraftLabs#1068 and its reviews: a rim or a
lip runs across the end of a wide part, so its skin is many times as wide as it is long, and the
foot ring of CamCraftLabs#1365 is 4.3 times as wide across as the ring is deep. The review of
CamCraftLabs#1063 (`wall_var_join.rs`) pins that the step at the end of a plate 29.45 mm wide is a
rim and no wall; the issue's bar is 3.6 mm wide, 2.25 across its end. The same profile on a plate
40 mm wide gives nothing, as before (`the_same_step_on_a_wide_plate_is_a_rim`).

Measured (this branch, pp and abs, the issue's part at Y 0 to 3.6 and the same profile on a plate
40 mm wide): 1.90 to 2.60 mm (36.8 %) at 2, 1, 0.5 and 0.25 mm, every run on the bar, and nothing
on the plate. A step up and back down in the middle of a bar gives nothing at those spacings. The two strips of item 1 keep
1.00 to 1.30 and 2.00 to 2.60 mm, and the bar of item 2 keeps no finding, at every spacing
(`wall_var_bar_end.rs`). Of 600 runs on random true ends of bars (1.5 to 3 mm thick, ends 1.25 to
1.55 times as thick and 0.5 to 1 times as long as high, at 1 and 0.5 mm) 491 give the two
thicknesses, 82 on `main`; the 109 others give the answer of `main`: none (102), or a finding with a
width or a length in it (7). Of the 102, 36 are bars at most 1.1 times as wide as thick, left out on
purpose, and 60 are ends within a tenth of as wide as high: the two measures are one region there.

**Missed on purpose.** A false finding on a right part is worse than a missed one. The end of a bar
gives no finding by this rule when its end face or a side leans out by more than 0.1 of its
thickness, or has a round that large at its top; when another part of the design is right beside it,
level with it; and when it is a pad narrower than the wall it stands on.

**Not changed.** A raised section in the middle that holds a ball of 0.9 times its height is a wall
by the ball (CamCraftLabs#1034), as on `main`, and the width of a section may still be named as
one, as on `main`. A raised section in the middle with a slope on one side may still pass for the
land behind a taper at the end of the part (CamCraftLabs#1068), as on `main`: `rim::at_the_end` looks
at most a quarter of the thickness down, over the top of a wall that goes on a little thinner.
CamCraftLabs#1578 has since changed that last one (`1578-sloped-section-is-no-end.md`).

**Dropped.**

- A second look in `rim::at_the_end`, just over the skin across: it kept those raised sections out,
  but took a thin lap lip at the foot of a tapered edge, or an end face that leans out, for a part
  that goes on, and lost right findings of `main` (review of CamCraftLabs#1572 at cbd5f56b). A lip
  and a bar that goes on thinner differ by degree only, so a limit on how thin it is moves the fault
  and does not end it.

- Asking `bar::thickness` for every part (dropping the early return of `wall_var::check`): the
  widths of a bar must give none to a part that had none (the reviewed decision of
  CamCraftLabs#1115), and it would not answer here anyway -- at 1 mm only 2 of 154 width measures
  stand over the end, under the 5 % share of its chunks.
- The ball tests with a slid ball (`fills_the_end`, CamCraftLabs#1447): the ball must fit in the
  end's own length, and 2.34 mm does not fit in 1.6 mm at any slide.
- Extending `taper::led` / `behind_a_taper` to steps: the taper machinery asks for sloped skins
  and for the added rule to run; a step face runs along the pull, and a part with a step end and
  no taper anywhere needs no added rule.
- Counting the end's measure in the share of the region beside it: a region's range comes only
  from its own walls, so the finding would still miss 2.60 mm.
- Telling the thick end from the face of a part with a pocket or a hole in it by the share alone:
  the notch floor of `wall_var_round::the_floor_of_a_notch_is_a_wall` reaches a wall at the same
  share (0.73) as item 3, so the share cannot tell them and the areas of the two faces can.
- A widest-chord method on `Skins`: the gate reads the two chords of `Skins::across_widths`
  instead, so `skin.rs` stays under 400 lines and the fan of directions is the rule's own.

**Cost to change.** The shares -- `LIKE_MOST` for the one thickness and the upper bound of the
joining wall, `RISE_MOST` for its lower bound, `END_AREA` for the end's face, `DRAFT` and `PLACES`
for where the part ends, `BAR_END` for the squareness -- are constants of `wall_var/rim.rs`
(`LIKE_MOST`: of `wall_var.rs`); changing one re-runs the sweeps of `wall_var_rim.rs` and `wall_var_bar_end.rs` and the tests of
`wall_var_round.rs` and `foot_ring1365.rs`. The any-share escape is one disjunction of
`regions_by`: taking it out returns the end to the rim rule and loses the finding of item 3 again.
The `step_end` flag is computed once per sample in `taper::pairs`, before the ledge flags that
read it.
