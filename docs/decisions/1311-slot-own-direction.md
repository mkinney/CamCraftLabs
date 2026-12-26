---
issue: 1311
summary: "A pocket floor at least twice as long as it is wide, and that fills 0.6 of the rectangle round it, gives the direction across the slot itself; any other floor still starts along the sides of the part"
---

## CamCraftLabs#1311 - A long floor gives the direction across its slot

**Decided.** The width of a pocket is first measured along two directions square to each other, and
then along the plane walls that these lines hit (CamCraftLabs#1253). The two directions now come
from the floor when its convex outline is at least twice as long as it is wide and the floor fills at
least 0.6 of the rectangle round it: across its smallest width, and along it (`walls::floor_axes`). Any other floor keeps the two sides of the part
(CamCraftLabs#1212). `pocket_floors` and `slotfix::widen` both use it.

**Why.** Where no plane wall gives the direction (walls stored as spline surfaces, teeth on both
walls), the width followed the turn of the slot in its plate: 3 mm read 4.24 mm at 45 degrees, and
MACH-DEEP-NARROW was lost. The floor turns with the slot. All 221 stored `*.brep.json` parts give
the same analysis as before, byte for byte, as stored and turned 30 degrees about Z.

**Dropped.** Following the normal of each curved wall: it changed three stored parts with round
floors (CamCraftLabs#1253). The floor's direction for every floor: a round or square one has no one
narrowest direction, so rounding in the mesh would choose it. The direction of a long floor that has a
bend: the narrowest direction of an L or a Z lies across the bend, so a 3 mm slot read 3.84 mm and lost
the finding that it had (review of #1371). The factors 2 and 0.6 are our own choice, not values from a
source. Over 102 slots, 3 mm wide and without plane walls (straight, L, U, T, Z, one bend, an arc),
the limit 0.6 gives at most 0.05 mm more than before for a slot along the plate; 0.5 gives 0.25 mm.

**Known limit.** With no plane wall to correct it, a floor shorter than twice its width still
follows the turn, and so does a slot with a large bend or branch: 3 mm still reads 4.24 mm at 45
degrees, as before. A long floor with a slight bend gives a direction up to about 10 degrees off.

**Cost to change.** Contained in `walls::floor_axes`. The tests are in
`crates/machinability/tests/turned_open_slots.rs`.
