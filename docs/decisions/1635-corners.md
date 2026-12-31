---
issue: 1635
summary: "MACH-SHARP-CORNER also judges an upright inside corner beside a round wall; a closed corner that turns by less than 50 degrees counts only when the smallest tool leaves at least 0.1 mm in it, and bends with only small flats between them are judged together; an upright wall at an angle in plan, or one that a setup of the plan cuts with the side of the tool, is no MACH-ODD-ANGLE and no MACH-DRAFT"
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
3. **Bends with small flats between them are one corner (CamCraftLabs#1636).** What the tool leaves in
   a bend is worked out from the walls that it touches when it is as near as it gets. From the bend the
   walls are followed both ways; each pair of them, one from each side, says how far it holds the tool
   off, and the most counts. This only adds findings to item 2. Walls that turn by more than 120
   degrees count as if they turned by 120, and more than 170 is no corner but a slot. A corner in small
   flats that turns by 50 degrees or more also counts below 0.1 mm when the tool leaves at least half of
   what it leaves without the flats, as a whole corner does under item 2. A corner also counts when the
   tool reaches the two walls that it touches, though it has no room in front of a tiny flat.
4. **A wall that the side of the tool cuts is no odd angle (CamCraftLabs#1639).** This holds for a flat
   wall that runs along the tool (within the 0.5 degrees that count as square) with nothing over it on
   98 % of its area, the share that also counts as reached. The tool is one that comes from the top or
   the bottom, when the settings allow it, or from a side that the plan already uses. A side that is
   only allowed does not count: the plan cuts a wall that leans from the top without it, and from
   there the wall does lean. The flat floor of a hole follows its hole: it is no odd angle when the
   hole is square to the part ([1255-frame-axis-and-square-holes.md](1255-frame-axis-and-square-holes.md)).

5. **Each kind of corner has its own measured value.** Between two flat walls, beside a round wall, and
   beside a wall too short for the tool: "fix all like this" goes by the measured value, so it stays
   within one kind, on the page, in the plugin and for a relief. Two kinds on one part are two problems
   in the score: three stored parts that stood at 39 or less lose 1.5 to 5 points more.

The 50, 120 and 170 degrees, the half and the 0.1 mm are our own numbers, not values from a source.

**Why.** A round wall hid a corner that no end mill makes, so the rating said that the part can be
made. In the other direction, 0.015 mm in a bend of 11 degrees "will fail" and capped the score at 39.
50 degrees lies between the corner of a hexagon (60), which something has to fit into, and that of an
octagon (45), which can be a round wall drawn with flats: with a very small tool a square or hexagon
corner leaves less than 0.1 mm and stays a finding.

Each bend alone misses a corner in small flats: a square corner in four bends of 22.5 degrees holds an R3
tool 1.2 mm off, and no bend alone leaves 0.06. 120 degrees is the widest turn at which a round that the
tool fits into stays quiet in flats, whatever their number: the flats lie up to R (1 - cos(t/2)) inside
the round, and two walls at 120 degrees leave just that, less than one bend of t alone.

**Dropped.** One corner with the summed turn, where a flat is shorter than R (tan(t1/2) + tan(t2/2)): it
is right for tiny flats, but a round of R2.99 in flats would count as a square corner, 1.24 mm for an R3
tool that leaves next to nothing. One finding for each such corner instead of one for each bend: each
bend where the tool leaves 0.1 mm keeps the finding that it had before. The 0.1 mm alone for every closed corner: with an R0.2 tool a square pocket would lose its
four corners. The formula for two flat walls beside round ones: at a turn of 28 degrees beside a hollow
R12 it gives 0.092 mm where an R3 tool leaves 0.106. Every allowed side for item 4: `odd_draft_rib` and
`compound_angle` with six sides have one setup, from the top, and would lose a finding that is right.

**Cost to change.** The numbers are `LEFT`, `REAL_CORNER` and `SHARE` in `corners.rs` and `WIDE` and
`HELD` in `cornerrun.rs`; the geometry is in `cornergeo.rs`, `cornerrun.rs` and `cornerpath.rs`, and the
walls of item 4 in `upright.rs`. The tests are `round_corners.rs`, `corner_steps.rs`, `corner_sweep.rs`
and `corner_kinds.rs` in `crates/machinability-web/tests` and `crates/machinability/tests/walls_in_plan.rs`.
