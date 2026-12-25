---
issue: 1212
summary: "the rating measures in the part's own horizontal frame, taken from the flat walls that bound the part, so a part turned about the setup axis rates as it lies straight"
---

## CamCraftLabs#1212 - The rating depends on how the part is turned about Z

**Decided.** Each check first finds the part's own horizontal direction (`Brep::frame`, `frame.rs`) from the flat walls that bound the part (every point of the part lies behind the wall). A direction and its square are the same, as the sides of a block are. The choice, best first:
1. The direction along the two sides that have the most area opposite each other, where a vise closes. Two walls count when the area they share is at least 3 mm long and 3 mm high. This is the default of the setting `min_grip` (its source is in `settings.rs`), not the setting itself: how a part is measured must not change with the vise. A side in several faces counts as one.
2. A direction with two walls that face apart or are square to each other, as two sides of a block are.
3. The axis of a taper: the walls lie the same on both sides of it. It is the direction of one of the walls, or lies midway between two walls that lean at most 15 degrees each (`drafts::MAX_DEG`), for a taper with round ends.
4. The direction of any other wall.

Of equal ones (in 1, of equal shared areas), the direction with the most wall area is taken, then the one with the most area of all flat walls, then the one nearest to the axes of the file.
- Walls inside the part (pockets, windows) do not count, however large they are.
- A wall leans at most 15 degrees from upright; a steeper lean is a sloped face and does not count.
- The area is summed in a window round each wall itself, as wide as the alignment of a stock side (0.999999, about 0.08 degrees). There are no fixed bins.
- The direction lies within 45 degrees of the X axis of the file, so a straight part with rounding in its normals keeps the axes of the file.
- A part with no flat outer wall uses all its flat walls, then its sloped faces. A part with none of them keeps the axes of the file.

Measurements bound to an axis of the file are made in that frame: the draft and the odd angle (`angles`, `drafts`), the two directions across a floor (`walls`), the enclosed corner (`corners`), the thin part (`workhold`), the freeform plan area (`freeform`) and the faces of the stock block (`stock_faces`). A comparison of two directions of the file needs no frame and uses none; a tool direction in a finding is the one of the settings.

The stock block of MACH-WASTE is the least-area rectangle round the part's plan (the convex hull of its points seen from above) times its height, and the finding prints that block. Three bounds have a slack of 1e-9, so that the rounding of a turn does not decide: a wall drafted at exactly the square-to-an-axis bound (0.5 degrees, the smallest stock taper) counts as a wall (`angles::ALIGN_EPS`), a hole exactly at the depth ratio is within it, and a face that a tool reaches over exactly 98 % is no undercut (`access::REACHED`). A side of the stock block must lie within 0.999999 of the frame, tighter than the 0.9999 (about 0.8 degrees) for the vertical axis.

**Why.** A part turned about the vertical axis of its setup is the same part, and must rate the same. Before, `pin_through_ok` dropped from 98 to 39 and `floor_through` from 100 to 39 when turned, each with a false MACH-HOLD "cannot be made". The stock lies along the outside of the part, so only the outside may choose the frame: a first version of this change added the walls of pockets, and a straight plate with nine deep pockets turned in it then got the same false MACH-HOLD. That version also counted area in bins of whole degrees; sides on the edge of a bin were split by rounding, and the answer depended on the turn again. A second version took the outer direction with the most area. On a tapered plate one slanted side can have more area than the two ends together, so the frame followed that side: the vise on the ends was lost, the angles were wrong, and a plate on a small foot got a false MACH-HOLD. A third version ranked walls that face apart and walls that are square to each other the same. The two sides of a 90-degree point are square to each other, so on a plate with short parallel sides they won by area, with the same false MACH-HOLD. A fourth version put walls that face apart first, whatever they share. On a plate with a 90-degree point at both ends, or with large corner chamfers, the slanted sides face apart but lie past each other: no vise closes on them, they won by area, and the vise on the side walls was lost. A chamfer of 0.5 mm on a gusset, too narrow for any vise, turned the frame by 45 degrees, and a correct MACH-DEEP-NARROW was lost.

`tests/rotation.rs` rates the 181 stored B-reps at 0, 30 and 45 degrees, a plate with turned pockets and tapered and pointed plates at more turns, and two parts with the tool from a side that turns with them. `tests/rotation_pairs.rs` does so for plates with two points, chamfered plates, and gussets with a small chamfer and a slot or a hole. The straight answers against `main` are in the pull request: four stored parts change (`sheet_holes_bad`, `sheet_holes_ok`, `draft-tormach.part`, `draft-tormach.halves`), and no score of a stored part does.

**Dropped.**
- Turning the part straight before the checks and mapping the findings back: the positions and the text would then name that frame, not the file the user loaded.
- A frame from the bounding box: the box of a part turned 45 degrees is larger than its stock, which is the fault itself.
- A frame from the least-area rectangle: for a right triangle the rectangles along the two short sides and along the long side have the same area, so rounding would choose.
- The 0.8-degree tolerance for a side of the stock block: it counts a 0.5-degree drafted wall as a face of the block, against MACH-DRAFT, which says that the side of the tool cuts it.

**Cost to change.** The frame is one function, and the checks take its result. Some parts do not get the frame that a person would choose. A round part with one small flat follows that flat, so a slot at another angle is measured along a slanted line (CamCraftLabs#1253). A kite whose sides lean more than 15 degrees follows one of its sides, not its axis (CamCraftLabs#1255). A gusset with its square corner cut parallel to its long side lies along that cut, not along its legs, once the cut is a face at least 3 mm wide: a vise holds it there, but a slot or a hole along a leg is then measured at 45 degrees (CamCraftLabs#1253, CamCraftLabs#1255).
