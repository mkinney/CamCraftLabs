---
issue: 1212
summary: "The machinability check rates a part laid straight by its own flat sides, so a part drawn at an angle gets the same rating; places stay in the file's axes, and a quarter turn cannot be told"
---

## CamCraftLabs#1212 - A part is rated as it is laid straight, not as it lies in the file

**Decided.**
- `analyze` first finds how the part lies about the vertical axis of its setup (`src/frame.rs`), turns it straight, rates it, and turns every place back. The vertical is Z, or X or Y when every tool direction runs along it. A part that lies straight is not turned: its numbers are the same bits as before.
- A part lies along the flat sides on its outline with the most area. A flat counts as a side when it is at least 0.4 of the part's length along it (our own number, so that the small flat of a round part does not count). Without such sides: its other upright flat faces and lying round faces, then its straight edges, then the smallest box round it. Of equal directions the one nearest the file's axes counts.
- The sides (front, back, left, right), the stock block, the part size and the axis names in the words are those of the part laid straight. The marks, the places in the words and the directions in the JSON setup plan are in the file's axes.
- A wall drafted at the limit of 0.5 degrees counts as drafted. The rounding of the file no longer decides it (1e-6 degrees of room).

**Why.** The jaws, the stock block, the probe rays for walls and floors, and the angles of the faces all ran along the axes of the file. On main, 100 of the 181 stored parts get another answer when the same part is turned by 30 degrees, and 16 of them get a new MACH-HOLD, a false "cannot be made". The other direction is as bad: findings go missing. A machinist lays the part square to the table, however it was drawn, so the turn is no property of the part. One turn before the checks makes every check right at once, also those that are written later.

**Dropped.**
- To turn only the jaws of MACH-HOLD: the other rules (waste, odd angle, thin walls, deep pockets, setups) would still differ, and the plan would hold the part along other axes than the stock block.
- The smallest box for every part: a plate with a chamfered corner or a triangle has its smallest box at an angle that no one clamps, and straight parts would change.
- To turn a part by up to 180 degrees, long side along X: straight parts that stand along Y would change their sides.

**Limit.** A rectangle has nothing that tells a quarter turn. A part drawn at 60 degrees is turned back by 30 and lies with its left side in front. With 4-axis indexing or a list of some sides this can give another answer than at 0 degrees, as for a part drawn at 90 degrees before.

**Cost to change.** The choice of the direction is one function (`Frame::of`). Saved ratings of parts at an angle change with it; those of straight parts do not.
