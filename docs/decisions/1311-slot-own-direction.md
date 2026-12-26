---
issue: 1311
summary: "A pocket floor at least twice as long as it is wide gives the direction across the slot itself; any other floor still starts along the sides of the part"
---

## CamCraftLabs#1311 - A long floor gives the direction across its slot

**Decided.** The width of a pocket is first measured along two directions square to each other, and
then along the plane walls that these lines hit (CamCraftLabs#1253). The two directions now come
from the floor when its convex outline is at least twice as long as it is wide: across its smallest
width, and along it (`walls::floor_axes`). Any other floor keeps the two sides of the part
(CamCraftLabs#1212). `pocket_floors` and `slotfix::widen` both use it.

**Why.** Where no plane wall gives the direction (walls stored as spline surfaces, teeth on both
walls), the width followed the turn of the slot in its plate: 3 mm read 4.24 mm at 45 degrees, and
MACH-DEEP-NARROW was lost. The floor turns with the slot. All 221 stored `*.brep.json` parts give
the same analysis as before, byte for byte, as stored and turned 30 degrees about Z.

**Dropped.** Following the normal of each curved wall: it changed three stored parts with round
floors (CamCraftLabs#1253). The floor's direction for every floor: a round or square one has no one
narrowest direction, so rounding in the mesh would choose it. The factor 2 is our own choice, not a
value from a source.

**Known limit.** With no plane wall to correct it, a floor shorter than twice its width still
follows the turn, and a long floor with a branch at one side can give a direction a few degrees off.

**Cost to change.** Contained in `walls::floor_axes`. The tests are in
`crates/machinability/tests/turned_open_slots.rs`.
