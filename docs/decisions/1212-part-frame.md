---
issue: 1212
summary: "the rating measures in the part's own horizontal frame, taken from the flat walls that bound the part, so a part turned about the setup axis rates as it lies straight"
---

## CamCraftLabs#1212 - The rating depends on how the part is turned about Z

**Decided.** Each check first finds the part's own horizontal direction (`Brep::frame`, `frame.rs`): of the flat walls that bound the part (every point of the part lies behind the wall), the direction in plan with the most area, where a direction and its square are the same, as the sides of a block are.
- Walls inside the part (pockets, windows) do not count, however large they are.
- A wall leans at most 15 degrees (`drafts::MAX_DEG`); a steeper lean is a sloped face and does not count.
- The area is summed in a window round each wall itself, as wide as the alignment of a stock side (0.999999, about 0.08 degrees). There are no fixed bins. Equal areas go to the direction with the most area of all flat walls, then to the one nearest to the axes of the file.
- The direction lies within 45 degrees of the X axis of the file, so a straight part with rounding in its normals keeps the axes of the file.
- A part with no flat outer wall uses all its flat walls, then its sloped faces. A part with none of them keeps the axes of the file.

Measurements bound to an axis of the file are made in that frame: the draft and the odd angle (`angles`, `drafts`), the two directions across a floor (`walls`), the enclosed corner (`corners`), the thin part (`workhold`), the freeform plan area (`freeform`) and the faces of the stock block (`stock_faces`). A comparison of two directions of the file needs no frame and uses none; a tool direction in a finding is the one of the settings.

The stock block of MACH-WASTE is the least-area rectangle round the part's plan (the convex hull of its points seen from above) times its height, and the finding prints that block. A wall drafted at exactly the square-to-an-axis bound (0.5 degrees, the smallest stock taper) counts as a wall within a slack of 1e-9 degrees (`angles::ALIGN_EPS`); the deep-hole ratio has the same slack at its bound. A side of the stock block must lie within 0.999999 of the frame, tighter than the 0.9999 (about 0.8 degrees) for the vertical axis.

**Why.** A part turned about the vertical axis of its setup is the same part, and must rate the same. Before, `pin_through_ok` dropped from 98 to 39 and `floor_through` from 100 to 39 when turned, each with a false MACH-HOLD "cannot be made". The stock lies along the outside of the part, so only the outside may choose the frame: a first version of this change added the walls of pockets, and a straight plate with nine deep pockets turned in it then got the same false MACH-HOLD. That version also counted area in bins of whole degrees; sides on the edge of a bin were split by rounding, and the answer depended on the turn again.

`tests/rotation.rs` rates the 181 stored B-reps at 0, 30 and 45 degrees, a plate with turned pockets at eight more turns, and two parts with the tool from a side that turns with them. The straight answers against `main` are in the pull request: four stored parts change (`sheet_holes_bad`, `sheet_holes_ok`, `draft-tormach.part`, `draft-tormach.halves`), and no score does.

**Dropped.**
- Turning the part straight before the checks and mapping the findings back: the positions and the text would then name that frame, not the file the user loaded.
- A frame from the bounding box: the box of a part turned 45 degrees is larger than its stock, which is the fault itself.
- A frame from the least-area rectangle: for a right triangle the rectangles along the two short sides and along the long side have the same area, so rounding would choose.
- The 0.8-degree tolerance for a side of the stock block: it counts a 0.5-degree drafted wall as a face of the block, against MACH-DRAFT, which says that the side of the tool cuts it.

**Cost to change.** The frame is one function, and the checks take its result. A part whose outer flat walls are small against its round outside (a disc with one small flat) follows that flat; if that gives a wrong answer, the choice of the walls in `Brep::frame` is the place to change.
