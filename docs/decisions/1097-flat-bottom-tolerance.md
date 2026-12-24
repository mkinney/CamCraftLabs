---
issue: 1097
summary: "mold check: a flat bottom that touches the parting plane is flush with it within its own file tolerance (every other face keeps the 0.0001 mm bound); a slice of a cut lower rounding belongs to it also when a hole's wall starts lower"
---

## CamCraftLabs#1097 - a flat bottom in a coarse file, a cut rounding beside a chamfered hole

**Decided.**

- **A flat bottom counts with its whole tolerance.** CamCraftLabs#1071 bounds the tolerance that
  counts at the parting plane to 0.0001 mm, so that a coarse file hides no hook. A bottom that leans
  by 0.0005 mm in a file with a tolerance of 0.001 mm was then an undercut. Now a plane that faces
  down, leans less than 1 in 1000, touches the parting plane and lies whole within its own tolerance
  of it is flush. All other faces keep the bound.
- **A cut rounding is one rounding.** A bore starts at the top of its chamfer, and the slices of a cut
  rounding that start higher were left out of it. A slice now belongs to the rounding when it touches
  the slice below it and is nowhere flatter than that one's end (within 3 degrees, `CARRY` in
  `parting.rs`, our own choice). The test of CamCraftLabs#1071 (the move holds nothing new) still
  decides whether the plane rises.

**Why.** What this can hide is a downward face that touches the plane and rises by less than 1 in
1000 from it. A ledge over the plane does not touch it and stays found at every tolerance (tested up
to 1 mm).

**Dropped.** Taking every curved or leaning face that joins the rounding, whatever its slope (the fix
tried in the issue): the plane then also goes over a side that flares out above the rounding, and
the flare is no longer reported. A higher bound for every face: it hides small roundings at the plane. Joining flat facets
to a rounding by their angle: a facet within 15 degrees of the pull and a wall that hooks look the
same to the check, so this is a limit in [mold.md](../mold.md), as is the coarse mesh of a round wall.

**Cost to change.** `flat_bottom` in `crates/mold/src/undercut.rs`, and `carries_on` in
`crates/mold/src/parting.rs`.
