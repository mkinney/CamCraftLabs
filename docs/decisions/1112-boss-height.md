---
issue: 1112
summary: "The MOLD-BOSS height runs from the plane the boss stands on to the top of the boss, over rounded or chamfered edges"
---

## CamCraftLabs#1112 - MOLD-BOSS: the height in the text leaves out a rounded top

**Decided.** `crates/mold/src/boss_height.rs` gives the two ends of a boss along its axis, and
judges both alike:

- An end that stands on a plane is the end of the cylinder there. The plane must look along the
  boss and meet the axis at that end, as far as its lean allows.
- A free end is the top: a walk over the edges of the part adds the faces that close it (a rounded
  edge, a chamfer or a dome: the kinds `torus`, `cone` and `sphere`). It takes only faces within
  the boss radius that are turned about the boss axis and look away from it, so never the wall of
  a hole, drafted or straight.
- The walk takes no flat. One square to the axis is no higher than the edge that leads to it. Any
  other can run on up a post: the side of a slot or of a flat that is cut through the post and on
  into the boss is one plane on both.
- The walk stops at an inside edge, and at a fillet that starts flat and gets steeper: there a
  post starts. A post stands on the top of the boss and is no part of its height. A cone or a dome
  that starts at the edge of the cylinder itself, with no shoulder, is the top of the boss. A
  point of flat sides (a pyramid) is not counted: the boss ends where its cylinder ends.
- A fillet at the foot of the boss counts, down to the floor.

So the direction of the cylinder axis in the file and the order of the edges do not change the
height. `Boss::at` is the middle of the same span. A boss with a sharp top edge and no fillet at
its foot keeps the height and the `at` that it had, with a post on it or without, and on a sloped
floor too (the height of its longer side).

`MOLD-BOSS-GAP` keeps its rule, that a wall counts when it rises over at least half of the boss
height, and now takes the whole height. Next to a boss with a rounded, chamfered or domed top, a
wall lower than half of the boss gave a finding when the height was that of the cylinder alone,
and gives none now.

**Why.** The medallion example (CamCraftLabs#970) has a raised center from Z 4.0 to Z 5.6 with
its top edge rounded by 1 mm. The fillet takes the top of the cylinder face down to Z 4.6, so
the length of the cylinder said 0.6 mm where the part is 1.6 mm high. The wall measure of the
finding does not use the height and was right.

**Dropped.**
- The highest point along the cylinder axis as the top (the first version of this change): a file
  may write the axis the other way round, and the boss then had a height of 0 and a false
  `MOLD-BOSS-GAP`.
- The direction of the top from the end that is nearest to the standing plane: a boss between two
  flanges, or a pin through a plate, stands at both ends or at neither.
- The height of a boss on a sloped floor from where its axis meets the floor: it is shorter than
  the side down the slope, and a wall there that is a side wall lost its finding.
- A walk to every flat or cone within the radius (the second version): it climbed a post that is
  no plain round pin. A 6 mm boss with an 8 mm D-shaft on it was 14 mm high, and a wall as high as
  the boss lost its `MOLD-BOSS-GAP`.
- A walk to flats too, with a stop at an inside edge (the third version): a slot or a flat cut
  through the post and 1 mm into the boss led it up the post, a 6 mm boss was 14 mm high, and the
  same finding was lost. A limit on how far such a flat may lean would let a cut with more draft
  through.
- The end of the cylinder as the foot of a boss with a filleted foot: the height was short by the
  fillet, and a wall just over half of the boss could lose its finding.
- Reading the top from the bounding box or from every face near the axis: a wall or a neighbour
  the boss stands in front of would raise the top.
- Keeping `at` at the middle of the cylinder faces while the height grew: `MOLD-BOSS-GAP`
  measures the overlap of the ranges `at +- height/2`, so the two must describe the same span.

**Cost to change.** The two ends are found in `boss_height.rs` alone. A rule that wants the length
of the cylinder can take it from the faces again.
