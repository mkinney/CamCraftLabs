---
issue: 1635
summary: "MACH-SHARP-CORNER also judges an upright inside corner beside a round wall; a closed corner that turns by less than 50 degrees counts only when the smallest tool leaves at least 0.1 mm in it, worked out from the room of the tool between all the walls round the corner; an upright wall at an angle in plan, or one that a setup of the plan cuts with the side of the tool, is no MACH-ODD-ANGLE and no MACH-DRAFT"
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
3. **What the tool leaves decides, not the bends of the walls (CamCraftLabs#1636).** In the plane
   across the edge the middle of the smallest tool is put as near to the corner as it gets while the
   whole tool is clear of all the walls of that body. The distance that is left counts, or what the two
   walls at the edge alone make it leave, if that is more. So small flats, bends to the outside, rounded
   points, split walls and steep tips have no rules of their own, and 0.1 mm is 0.1 mm in all of them.
   - **A right round in flats is no corner.** The flats of a round that the tool fits into can hold it
     off by more than 0.1 mm in a steep tip: the R3 tool by up to 0.278 mm in a tip of 10 degrees with
     a round of R3 in 6 chords. Such a bend has no finding when the tool leaves at most
     0.02 mm once each flat is the round that it is a chord of, for rounds of up to 1.25 times the
     radius of the tool, and when its two flats alone leave less than 0.1 mm.
     This also holds where the tool has no room in the flats at all: a round hole drawn in flats that is
     meant for the size of the tool has no finding, though the tool does not go into it as drawn. With
     the R3 tool and the points of the flats on a circle of 6 mm, a hole in 12 flats has all its corners
     named, since two of its flats alone leave 0.106 mm; one in 13 flats or more has none. On a circle of
     5.99 mm the round itself is too small for the tool, and a hole in 20 flats has all its corners named.
   - **Very small tools.** A corner between flat walls that is drawn in small flats and turns by 50
     degrees or more also counts below 0.1 mm when the tool leaves at least three quarters of what it
     leaves without the flats, as a whole corner does under item 2.
   - **In doubt the finding stays.** Where the tool has no room at all, as in a slot narrower than the
     tool, each bend counts, as before, but for the right rounds in flats above.
   - A corner also counts when the tool reaches the two walls that hold it off, though it has no room in
     front of a tiny flat. Walls that turn by more than 175 degrees, or that hold it further off than
     their own corner would, are not of this corner.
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

The 50 and 175 degrees, the three quarters, the 1.25, the 0.02 mm and the 0.1 mm are our own numbers, not values from a source.

**Why.** A round wall hid a corner that no end mill makes, so the rating said that the part can be
made. In the other direction, 0.015 mm in a bend of 11 degrees "will fail" and capped the score at 39.
50 degrees lies between the corner of a hexagon (60), which something has to fit into, and that of an
octagon (45), which can be a round wall drawn with flats: with a very small tool a square or hexagon
corner leaves less than 0.1 mm and stays a finding.

Each bend alone misses a corner in small flats: a square corner in four bends of 22.5 degrees holds an R3
tool 1.2 mm off, and no bend alone leaves 0.06. The room of the tool is the question itself, so it needs
no rule for each way to draw a corner.

**Dropped.** A walk along the walls from the bend, which ended at each bend to the outside and counted
walls that turn by more than 120 degrees as 120: one bend of 0.1 degrees to the outside, or points
rounded to 0.01 mm, hid a corner where the tool leaves 1.2 mm, and a steep tip hid up to 0.95 mm. One corner with the summed turn, where a flat is shorter than R (tan(t1/2) + tan(t2/2)): it
is right for tiny flats, but a round of R2.99 in flats would count as a square corner, 1.24 mm for an R3
tool that leaves next to nothing. One finding for each such corner instead of one for each bend: each
bend where the tool leaves 0.1 mm keeps the finding that it had before, but for the right rounds of item 3. The 0.1 mm alone for every closed corner: with an R0.2 tool a square pocket would lose its
four corners. The formula for two flat walls beside round ones: at a turn of 28 degrees beside a hollow
R12 it gives 0.092 mm where an R3 tool leaves 0.106. Every allowed side for item 4: `odd_draft_rib` and
`compound_angle` with six sides have one setup, from the top, and would lose a finding that is right.

**Cost to change.** The numbers are in `cornerjudge.rs` (`LEFT`, `REAL_CORNER`, `SHARE`, `RIGHT`, `HELD`)
and `cornerroom.rs` (`RIGHT`, the 1.25); the geometry is in `cornergeo.rs`, `cornerroom.rs`,
`cornersearch.rs`, `cornersection.rs` and `cornerpath.rs`, and the walls of item 4 in `upright.rs`. The tests are
`round_corners.rs`, `corner_room.rs`, `corner_steps.rs`, `corner_sweep.rs` and `corner_kinds.rs` in
`crates/machinability-web/tests` and `crates/machinability/tests/walls_in_plan.rs`.
