---
issue: 308
summary: "machinability MACH-THIN-WALL: a tool direction counts as reaching a planar face from the side within 10 degrees of its plane (`SIDE_DEG`, was the 0.05 dot cutoff, 2.9 degrees), so a drafted wall is measured along its height and not its length; the new `drafted_rib` test part (crossing 3 degree drafted ribs, no MACH-THIN-WALL) and four unit tests pin it; the floor's span stays a rule question of its own"
---

## CamCraftLabs#308 - MACH-THIN-WALL takes a drafted wall's length as its height

**Decided.** `wall_height` in `crates/machinability/src/walls.rs` counts a tool direction as
reaching a planar face from the side when the direction runs within 10 degrees of the face's
plane (`SIDE_DEG`), where it used to be within about 2.9 degrees (the dot cutoff of 0.05). A
drafted wall is therefore measured along its height, not its length. Four unit tests in
`walls_tests.rs` pin the measurement (drafts of 1, 3 and 5 degrees under the top-only default and
the six sides; the vertical-wall, horizontal-face and past-tolerance controls), and the new test
part `drafted_rib` -- a 100 x 100 x 10 floor with two ribs crossing at its centre, 20 mm tall,
each side drafted 3 degrees and 3.0 mm thick at mid-height, the isogrid sample of the issue with a
thicker floor -- is checked in every lane (`expected.json`: four MACH-ODD-ANGLE notes for the
drafted faces, no MACH-THIN-WALL).

**Why.** The 3 degree draft of the issue's sample leaves the rib side's normal sin 3 deg = 0.052
off horizontal, just past the 0.05 cutoff, so +Z was dropped and the only direction left was the
one along the rib: the rib half's 49.0 mm length became its height, the ratio 16.4 passed the
`max_wall_ratio` of 12 and each rib half was flagged (reproduced on the sample at this commit:
"face 7 is 2.99 mm thick and 49.0 mm high", four of them, plus the base plate the issue leaves
open). With the height, 20 mm, the ratio is 6.7 and nothing is flagged. Under the top-only default
(the default since CamCraftLabs#261) the old cutoff made it worse in the other direction: no
direction was left at all, the height measured 0 and the ratio check was skipped, so a truly thin
drafted wall was never flagged. 10 degrees covers the issue's 1 to 5 degree examples with room for
a deeper draft: at 10 degrees every candidate direction's extent is within 1.5 % of the face's own
extent along it (cos 10 deg = 0.985), so the smallest extent is still the wall's smallest in-plane
dimension. Axis-aligned walls and floors are untouched -- their directions meet the normal at 0 or
90 degrees, never between -- and the other 20 parts of `expected.json` keep their findings (the
four MACH-ODD-ANGLE notes of `drafted_rib` are that rule's own reading of a 3 degree face).

**Dropped.**
- A 5 degree tolerance, exactly the issue's example: a 6 degree draft would stay broken, and the
  wider tolerance changes nothing for axis-aligned geometry.
- Measuring each direction's extent along its projection into the face's plane instead of
  filtering directions: it would also change what a 45 degree chamfer measures (its width instead
  of its length), beyond this bug.
- Raising `max_wall_ratio` or exempting drafted faces from the rule: the measurement was wrong,
  the limit is not.
- The floor's span (a horizontal face's height is its smallest extent along X or Y): the issue
  leaves it a rule question of its own ("Possibly related"), so the fix keeps the old behaviour (a
  unit test pins it) and the test part's floor is 10 mm thick to stay away from that ratio
  boundary; on the issue's 4 mm sample the base plate is still reported, as the issue describes.

**Cost to change.** The tolerance is one constant (`SIDE_DEG`); a draft past 10 degrees is still
measured along the face's in-plane directions only (a unit test pins that). Raising it later needs
a re-check that no face within the new tolerance measures a smaller extent than its height; the
part tests and the `expected.json` counts are the gate.
