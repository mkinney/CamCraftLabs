---
issue: 1635
summary: "MACH-SHARP-CORNER also judges an upright inside corner beside a round wall; a closed corner that turns by less than 50 degrees counts only when the smallest tool leaves at least 0.1 mm in it; an upright wall turned in plan, or one that a setup of the plan cuts with the side of the tool, is no MACH-ODD-ANGLE and no MACH-DRAFT"
---

## CamCraftLabs#1635, CamCraftLabs#1636, CamCraftLabs#1639 - Walls and corners

**Decided.**

1. **Round walls count (CamCraftLabs#1635).** A straight upright inside edge is a corner between flat
   walls, cylinders and other upright surfaces, with the direction of each wall taken at the edge.
   What the smallest tool leaves there is worked out for the real walls: its middle lies its radius R
   from a flat wall, r - R from the axis of a hollow wall of radius r and r + R from that of one that
   stands out.
2. **A slight bend is no corner (CamCraftLabs#1636).** The 0.1 mm of
   [1356-open-corner.md](1356-open-corner.md) now holds for closed corners too, when they turn by less
   than 50 degrees. A closed corner that turns by more counts however little the tool leaves. This
   replaces the line under "Dropped" there that kept closed corners out of the limit.
3. **A wall that the side of the tool cuts is no odd angle (CamCraftLabs#1639).** This holds for a flat
   wall that runs along the tool (within the 0.5 degrees that count as square) with nothing over it on
   98 % of its area, the share that also counts as reached. The tool is one that comes from the top or
   the bottom, when the settings allow it, or from a side that the plan already uses. A side that is
   only allowed does not count: the plan cuts a wall that leans from the top without it, and from
   there the wall does lean. The flat floor of a hole follows its hole: it is no odd angle when the
   hole is square to the part ([1255-frame-axis-and-square-holes.md](1255-frame-axis-and-square-holes.md)).

The 50 degrees and the 0.1 mm are our own numbers, not values from a source.

**Why.** A round wall hid a corner that no end mill makes, so the rating said that the part can be
made. In the other direction, 0.015 mm in a bend of 11 degrees "will fail" and capped the score at 39.
50 degrees lies between the corner of a hexagon (60), which something has to fit into, and that of an
octagon (45), which can be a round wall drawn with flats: with a very small tool a square or hexagon
corner leaves less than 0.1 mm and stays a finding.

**Dropped.** The 0.1 mm alone for every closed corner: with an R0.2 tool a square pocket would lose its
four corners. The formula for two flat walls beside round ones: at a turn of 28 degrees beside a hollow
R12 it gives 0.092 mm where an R3 tool leaves 0.106. Every allowed side for item 3: `odd_draft_rib` and
`compound_angle` with six sides have one setup, from the top, and would lose a finding that is right.

**Cost to change.** The two numbers are `LEFT` and `REAL_CORNER` in `corners.rs`; the geometry is in
`cornergeo.rs` and the walls of item 3 in `upright.rs`. The tests are
`crates/machinability-web/tests/round_corners.rs` and `crates/machinability/tests/walls_in_plan.rs`.
