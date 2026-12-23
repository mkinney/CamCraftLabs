---
issue: 1060
summary: "MOLD-WALL-UNIFORM gets no tolerance on its 3 : 1 limit: a step on a cylinder or cone counts only when it is there on the true round surface, so a permitted 3.05 : 1 taper of a small tube gives no finding and a taper just over the limit keeps its one"
---

## CamCraftLabs#1060 - mold: a permitted taper of a small tube is no step in the wall

**Decided.** The limit of MOLD-WALL-UNIFORM stays strict, without a tolerance. A pair of samples that
reads as a step is checked again when a cylinder or cone is on a side of the wall
(`crates/mold/src/rounds.rs`): both walls are measured between the true round surfaces, not between
the flat triangles. When that pair is within the limit, 81 points on each of two or three lines
through it are measured in the same way, and the step is dropped only when none of those show one. A
step between flat or freeform faces is not checked again. One that can't be measured on the round
surface is kept, also when the wall there differs by more than 0.1 mm from the one on the mesh: flats
do not move a wall that far, so that ray met something else.

**Why.** The error comes from the flats. A ray near the edge of a flat meets the flat beside the
opposite one, which is a little farther away: about 0.005 mm on a tube of 16 mm in 64 flats. With a
change of 0.4 mm that is the 1.4 % of the issue. The points of the mesh are on the true surface, so
the cylinder or cone comes from them. The axis is the one that the file gives, or the one that the
triangles of the face give, and it is used only when every point is within 0.001 mm of the surface.

A series of 1,000 tubes (10, 16 and 24 mm; flats in line and not; tilted; drafted outside, without a
given axis): of the 400 tapers of 2.90 to 2.99 : 1, `main` and this change report the same 364, with
the same numbers. Of the 600 of 3.01 to 3.10 : 1, `main` reports 81 and this change 15. Those 15 are
drafted tubes with a taper of 3.01 : 1 along the axis; across the drafted wall, where the rule measures,
it is 2.99 : 1.

On the 177 stored parts (`*.brep.json`, as PP and as ABS) every row stays, with the same text and numbers.

**Dropped.** A tolerance of 2 % on the slope (the first version of CamCraftLabs#1067). It lost real steps
that the samples read only just over the limit: a taper of 2.9 : 1, and the parts of two tests of
CamCraftLabs#967 and CamCraftLabs#977. Finer samples alone: they have the same flats.

**Cost to change.** `rounds.rs` is on its own, called from `refine::find` and `abrupt::add_missed`.
Spheres and tori keep the measure on the mesh.
