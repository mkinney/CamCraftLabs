---
issue: 1230
summary: "the section shortcut of MOLD-WALL-VAR does not apply to a low foot ring under a cup: a ring lower than it is thick, with a thinner and taller wall of its own past the plate it stands on; the pull does not matter, so a wheel keeps its finding at every pull"
---

## CamCraftLabs#1230 - the width of a low foot ring is no wall on the plugin's mesh either

**Decided.** The section shortcut of `is_wall_earlier` (a region counts as a wall when the least section across under the ball is at most `END_SECTION`, 1.5, times its thickness) does not apply to a low foot ring under a cup (`rises::is_foot_ring`). A region is one when at every measure of it

- past the plate that the ring stands on comes a wall of its own, thinner than the ring by more than 10 % and more than 1.5 times as high as it is thick: the test of CamCraftLabs#1203 (`past`), with its numbers;
- the ring, from the plate to its tip, is lower than it is thick.

Such a region counts as a wall only by a ball that fills it, or through `rises::rises_to` (CamCraftLabs#1183). The rule uses no pull.

**Why.** The plugin reads the STEP of the cup of CamCraftLabs#1203 (tools/mold-parts/cup1203.json) with about 30 steps on a round face of radius 20, coarser than the 48 to 128 steps of the mold tests. On that mesh the tip band of the ring forms one region that passes the 5 % share of `pad_area_share`. The ball beside it lies on the inner side of the ring, short of the wall of the cup, and the section there is 2.50 mm: the floor of 1.5 mm and the ring of 1 mm (measured at the shortcut). That is less than 1.5 times the 1.94 to 2.00 mm of the tip, so the ring passed as the short thick end of a plate, and the cup, with a wall and a floor of one thickness, got 1.42 to 2.02 mm. What tells the ring from such an end, and from the rim of a wheel, is what stands past the plate: the wall of the cup, nothing, or the other half of the rim.

**Dropped.**
- *Every measure on a narrow skin that stands out of the part* (`taper::Pairs::narrow`, the first version of this change). That flag is worked out only across the pull or beside a sloped skin, so the answer turned with the pull, and it does not tell a ring on one face from a rim on both. Wheels lost right findings at 20 and 45 degrees ([review of CamCraftLabs#1268](https://github.com/mkinney/CamCraftLabs/pull/1268#issuecomment-8054198691)): 140 of 1,029 in our sweep, and 6 of 192 on plates with a thick end.
- No section shortcut for any region: the short thick end of a plate (CamCraftLabs#1063) is then no wall.
- A finer mesh in the plugin: the rule would still be wrong on every coarse mesh, and every check would cost more.

**Known limits.** *False findings left (CamCraftLabs#1284).* On 54 cups exported from SolidCraft (wall and floor 1.5, 2 and 2.5 mm, ring 1.5, 1.7 and 2 times as wide and 0.4 times as high as wide, fillet 0, 0.5 and 1 times the wall, ring plain or sloped; pp), these still have one at +Z, 20 or 45 degrees: 19 at 1 mm spacing (19 before), 25 at 2 mm (28 before). At +Z they are the cups with a ring 1.5 times as wide and sloped sides, and those with a ring twice as wide and no fillet. The shallow trays of CamCraftLabs#1203 stay too. A rim whose taller half is thinner looks like a cup on its ring, as in CamCraftLabs#1203; none of the 3,456 runs on such rims changed.

**Cost to change.** `is_foot_ring` and `past` in `wall_var/rises.rs`, and one condition in `is_wall_earlier`. The tests are the two files `wall_var_foot_ring.rs`, of the plugin (STEP) and of the mold crate.
