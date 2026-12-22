---
issue: 1060
summary: "MOLD-WALL-UNIFORM counts a pair of wall measures as a step only when its read slope is steeper than the 3 : 1 limit by more than 2 % (the read of a permitted taper comes out up to 1.4 % steep on the audit series), so the issue's 3.05 : 1 tube gives no finding and 2.9 : 1 still does; the #977 tube test moves to a step that reads clearly over the band"
---

## CamCraftLabs#1060 - mold: MOLD-WALL-UNIFORM no longer reports a taper the rule permits

**Decided.** A pair of wall measures counts as a step of MOLD-WALL-UNIFORM only when the slope it
reads is steeper than the taper limit by more than 2 %: in `refine::steps`, the test
`d < taper * change` became `d * 1.02 < taper * change` (`TAPER_TOL = 0.02`). It applies to both
looks of the rule, the samples of `refine::find` and the samples of the other rules in
`abrupt::add_missed`, which share this test. The limit itself (3 : 1,
`data/mold/rules/MOLD-WALL-UNIFORM.json`) does not change. A taper of exactly 3.00 : 1 was already
not reported, the test is strict; the tolerance adds headroom for the read, it does not move the
boundary.

**Why.** The issue's example, a tube of 16 mm outside diameter with a bore of radius 7.0 to
6.6 mm from z 4.66 to 5.88, a taper of 3.05 : 1 the rule permits, was reported: a pair of the
rule's own samples reads a slope of 0.33349 against the limit of 0.33333, the number of the
audit, reproduced by `tests/wall_step_tube.rs`. The audit series of the issue (8,532 tubes,
tapers 2.96 to 3.30) reads at most 1.4 % over the limit on a permitted taper and reports nothing
at 3.08 or more, so a tolerance above 1.4 % removes every reported taper of the series. 2 % leaves
about 0.6 points of headroom over the worst read, for meshes and parts the series did not cover,
and stays below the 3.4 % of a 2.9 : 1 taper (0.3448 against 0.3333), which keeps its finding:
the issue's two Done means, both carried by tests. The steep read is a property of the mesh: a
sample's ray runs along the normal of a flat of a turned face, and the pair of reads on the
flats of such a face comes out a little steep, by up to 1.4 % on the series.

The tolerance also reaches the tube of the #977 regression test. Its step, a bore wall of 1 to
1.3 mm over 0.6 mm, a taper of 2 : 1, was carried by a pair that reads 0.33801, 1.403 % over the
limit: the same number as the audit's worst false read, 1.4 % over. No tolerance that removes the
false reads of the series can keep it, so the test's tube moves to a wall of 1 to 1.35 mm over
the same 0.6 mm, a taper of 1.7 : 1: its step reads 0.361, 8 % over the limit, clearly outside
the band, and the test still proves that a short taper in a bore keeps its row. What the move
costs: the updated test passes at 83ed3f78, the head before the #977 fix, so it no longer tells
the fix from its absence. A scan of turned tubes (bore radius 6.60 to 6.74 mm, band from 4.52 to
5.02 mm) found none where the borrowed samples alone carry a step that reads over the band and
the pre-fix head loses it: every such tube also has a step on one flat, which the pre-fix head
keeps. The keeping of a step on a curved face by the samples of the other rules (`abrupt.rs`)
therefore loses its dedicated regression test; `wall_step_worst.rs` still guards the largest
change of a repeated step that only the borrowed samples show.

The tolerance also reaches the CamCraftLabs#967 test `a_step_just_over_the_measuring_tolerance_keeps_its_row` (`crates/mold/tests/wall_step.rs`): a step of 0.25 mm on a flat plate of 60 mm wide, whose row was carried by one borrowed-sample pair reading 0.338, 1.4 % over the limit — the same band as above. The test's plate moves to 45 mm wide (the strip 22.5 mm): the claim is unchanged — the 0.25 mm change is still just over the measuring tolerance of 0.20 mm, and two samples show the step only when they are very near to each other — but the carrying pair now reads 0.25 mm within 0.60 mm, a slope of 0.417, 25 % over the limit, clearly outside the band. The smaller plate keeps the step out of sight of the rule's own finer samples, as on the 60 mm plate, so the row still comes from the borrowed samples. Unlike the #977 test, the updated test passes at the head before the fix as well, as the old one did: it guards the measuring tolerance, not the read band.

**Dropped.**

- A tolerance of 1.5 %: it removes the series' worst read (1.4 % over) with 0.1 points of
  headroom; the read depends on the mesh and the part, and the issue asks for about 2 %.
- A tolerance on the wall change (`STEP_TOL_MM`) instead of on the slope: the error shows in the
  slope read, not in the thickness change, and a larger change tolerance would drop real short
  steps too; the tests of CamCraftLabs#967 rest on the present change tolerance.
- A rule limit (for example `taper_tolerance`) in `data/mold/rules/MOLD-WALL-UNIFORM.json`: the
  3 : 1 limit is design guidance from Malloy and Bryce; the tolerance is a property of the
  checker's measurement, not of the design rule, so it stays a constant of the code, 2 % of
  whatever `taper_ratio` is set.
- A tolerance that only the curved faces get: the issue's false finding and the #977 finding both
  lie on the outer wall of the tube, so no kind of face separates them; only the read slope does.
- A tolerance on the samples of the rule alone, with `abrupt::add_missed` (the samples of the
  other rules) left strict: it would keep the #977 test as it was, but it would leave every false
  finding that only the borrowed samples show, a permitted taper read steep on the samples of the
  other rules, so the audit's "remove all of them" would not hold. The noise band belongs to the
  slope test, which both looks share.

**Cost to change.** The tolerance is one constant, `TAPER_TOL` in `crates/mold/src/refine.rs`,
the tube tests in `tests/wall_step_tube.rs`, and the measuring-tolerance test in `tests/wall_step.rs`. A different number needs the audit series of
the issue run again, the triage of CamCraftLabs#977: the band has to stay above the worst read of
a permitted taper and below the taper that must still be reported.
