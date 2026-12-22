---
issue: 646
summary: "gravity casting rule `CAST-JUNCTION`: the largest circle in an L, T or X wall junction over 1.2 x the thickest wall there is costly (method: US Navy Foundry Manual PDF p. 19, Campbell pp. 132-133 as the issue gives them, not read for this change but read since, see 646-junction-sources.md: a book rule may now be unchecked when it names an open question for its source, and its findings say so; the 1.2 is our own choice), measured on an exact cut, not on voxels; a junction within 2 x the section of a CAST-RISER feeder is fed; risers and ingates of `mold make` planted on a wall too; the issue's staggered R2 example cannot pass, as a larger fillet makes the circle larger"
---

## CamCraftLabs#646 - Hot spots where the walls of a casting meet (CAST-JUNCTION)

**Decided.** A new costly rule, `CAST-JUNCTION`, for the four gravity casting processes. Behind
each straight inside corner the part is cut square to the corner, and the largest circle that fits
in the junction is compared with the thickest wall that leaves it. Above 1.2 x (`wall_ratio`) it is
a finding. Two walls at an angle are an L, three a T, four or more an X. A junction within 2 x the
section of a feeder that `CAST-RISER` asks for (`feed_distance_ratio`) counts as fed. `mold make`
makes the same comparison where a riser or an ingate is planted on a wall.

**Why.** The method is in two sources that agree, as the issue gives them: US Navy, Foundry Manual
(1958), PDF p. 19, and Campbell, Castings Practice (2004), pp. 132-133. Neither gives a limit. The
1.2 follows the modulus ratio of `CAST-RISER`, as the issue proposes, and is our own choice; the
finding says so. The feeding distance is the one in the `CAST-RISER` row (Chastain p. 105).

**The sources were not opened for this change.** The method and the pages are the issue's, so
`source_checked` is false and the findings of the rule say "page not yet checked". The table check
refused every book rule without the flag. It now accepts one that names an open question which
needs a source, here `OPEN-JUNCTION-PAGES`, and a test lists the rules in that state
(`CAST-JUNCTION` only). To close it, read the two pages against the rule text, set the flag, and
remove the question and the entry in `crates/mold/tests/sources.rs`.

**Read since.** Both pages were read later and the rule is now `source_checked`, so the paragraph
above is history: see [646-junction-sources.md](646-junction-sources.md).

**One finding for each junction.** Cuts on one line are one junction when their corners run side by
side, or when the circle fits all the way through the gap between them, as it does where another
wall crosses. A rib with a notch, and separate junctions in line, are separate findings.

**What does not count as a junction.** The metal has to run on along the corner, through the whole
circle, for at least the circle's diameter. At the short end of a rib it does not: the cut there
runs along the rib and would measure its length. A direction that is open only towards an outside
corner of the outline, so that its width halves on the way out, is no wall. Both limits are our own
choice and can hide a junction whose corner is shorter than its circle.

**Risers.** A riser is round, so the wall may run past it in any direction, not along X only. It has
to be open on both sides in three directions next to each other, 15 degrees apart, so the corners of
a small pad under the riser do not count.

**One example of the issue does not hold.** The issue asks for no finding on staggered ribs with
R2 on a 4 mm wall. A larger fillet leaves room for a larger circle, so with ribs as thick as the
wall that T gives 1.5 x, more than the 1.31 x of the R0.5 T that the issue wants reported. No limit
on the inscribed circle can report the second and pass the first. The rule follows the method and
the 1.2, and reports both. What does pass is a thinner joining wall: 0.6 x the wall with R0.8 gives
1.18 x. For the same reason staggering an X of equal walls makes the hot spot smaller (1.31 x, not
1.52 x, with R0.5) but does not clear the finding, and the suggestion says so.

**Dropped.** The voxel wall map that the issue proposes: its voxels are about half a wall and its
distances are chamfer distances, so it cannot tell 1.25 x from 1.2 x. Only T and X junctions, as
the issue's proposal has it: its title, its problem and both sources name L junctions too, so an L
is reported when its circle is over the limit. Junctions along a curve, such as a round boss on a
plate: `CAST-RISER` reports the thick ones.

**Cost to change.** The two limits are in `data/mold/rules.json`. Another limit changes the count
in the `cast-rib` case of `data/mold/expected.json` and the circles in
`crates/mold/tests/cast_junction.rs`.
