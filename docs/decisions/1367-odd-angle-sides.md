---
issue: 1367
summary: "A hole square to a side of a point, or to a corner cut beside slotted sides, keeps its odd angle; one in the leg of a gusset with a larger cut, or in a flat of a polygon with an odd number of sides, has none"
---

## CamCraftLabs#1367 - Which sides of a plate a hole can be square to

**Decided.** The bounds of `Brep::square_walls` (now in `crates/machinability/src/square_walls.rs`) that CamCraftLabs#1255 set are changed in three places. The bound for two sides that face apart (0.75) is as it was.

- **A side counts from its first end to its last.** An open slot in a side takes nothing from its length. Before, the width of the slot was taken off, so slots in the sides of a plate made its corner cuts look as good as the sides.
- **Two walls square to each other, with none opposite, are the legs of a gusset** when each is at least as large as what the vise closes on, and the direction of the vise has no square corner of its own, or one with sides of less than a quarter (0.25) of the legs. Before, the areas of all walls were added up (0.7). That sum stays only for a part where no two sides can be gripped.
- **A flat of a regular polygon with an odd number of sides** is as good as the flat that the frame follows: the walls lie the same on both sides of each of them, and it is as large (0.75).

**Why.** A sum of areas does not tell a gusset from a plate with a point. The plate has side walls square to its base, and a vise closes on them; the gusset has only the long side and the cut. So the square corner of the held direction is what tells them apart. The four parts of the issue, 20 mm thick, hole D8 in the side named, at every turn that was tried:

| Plate | Hole in | Before | Now |
|---|---|---|---|
| point 100 wide, side walls 30 and 45 mm | a side of the point | no note | 45.0 degrees |
| point 100 wide, side walls 10 mm | a side of the point | no note | no note, see below |
| 100 x 100, four cuts of 25 mm, slots 4 x 8 mm in all sides | a cut | no note | 45.0 degrees |
| gusset 60 mm, cut 22 mm | a leg | 45.0 degrees | no note |
| 3, 5, 7 and 9 equal flats | a flat | 10 to 30 degrees | no note |

**What stays.** The point with side walls of 10 mm gets no note, and that is meant. Its outline is that of a gusset with legs of 85 mm and its two tips cut off, and the hole is square to a leg 71 mm long. The outline cannot say which of the two it is, so a bound must: side walls under a quarter of the sides of the point (17.7 mm on this plate) are cut tips. A gusset whose cut is longer than what is left of its legs (more than 0.41 of the leg) is a bar with two slanted ends, and a hole in such an end keeps its note. Slots so wide that less of the sides is left than the corner cuts have (20 mm wide in all four sides of the plate above) turn the frame itself to the cuts, because a vise then has more to close on there; a hole in a cut is then along the frame and has no note. A hole in a slanted side of a wedge keeps its note, because the wedge is not the same on both sides of that side.

**Dropped.** A different bound for the sum of areas: the gusset with a cut of 22 mm has 0.65 and the point with side walls of 45 mm has more than 0.7, so no value is right for both. No note for a hole in any wall that is the only one in its direction: it would hide the note of the wedge. Changing the frame: it follows what a vise closes on, which CamCraftLabs#1212 decided.

**Cost to change.** Three constants and one comparison in `square_walls.rs`. The tests are `crates/machinability/tests/odd_angle_sides.rs` and `rotation_pairs.rs`.
