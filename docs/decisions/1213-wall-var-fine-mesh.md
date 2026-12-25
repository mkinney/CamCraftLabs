---
issue: 1213
summary: "the rim of a wheel on a fine mesh is a main wall of MOLD-WALL-VAR by what stands on the web, not by the ball: a ray measure counts there without its ball only when its rim goes on through a thinner plate and is at least as high as it is thick; a low rim and a foot ring have no such measure"
---

## CamCraftLabs#1213 - the rim of a wheel on a fine mesh is one wall

**Decided.** After the earlier rule of `MOLD-WALL-VAR`, which is as it was, one more step looks for the rims of wheels that it left out (`wall_var/wheel.rs`). It takes the ray measures between nearly parallel skins, with or without the ball that `Field::wall` asks for, and keeps those that are each across a rim that

- stands on both faces of a plate thinner than itself, by the test of CamCraftLabs#1194 and #1203 (`past_a_plate`), with its numbers;
- is at least as high in all, the plate included, as it is thick.

A group of like thickness of them is a main wall when it has the share that every main wall needs (`pad_area_share`, 5 %). The share is of all wall measures and the ones added here. The range is that of the measures the ball accepts. The step does nothing where the earlier rule has a wall about as thick (within 10 %, `LIKE_MOST`), or where no measure without its ball is on such a rim.

**Why.** The wheel of CamCraftLabs#1194 gave no finding on many meshes of 112 and more steps. The samples of its rim near the edge of their skin lose their ball to the taper of the tip. What is left parts into arcs, at 128 steps and 1 mm four of 56 of 2,008 measures (2.8 %), and each arc is dropped by itself. At 124 and 136 steps the arcs pass the share with the lost samples, but in none of them does a ball show a wall. The ball is the wrong witness there; the web, and the rim on both sides of it, are the right one.

**Dropped.**
- *Added measures that count in the share when the accepted ones part into clusters* (the first version of this change). The measures of a low rim and of a foot ring part in the same way, so their width became a wall: a rim 3 mm wide and 1.5 mm high on a plate of 2 mm gave 2.00 to 3.00 mm, and an even cup of 2.5 mm on a low ring gave 2.50 to 4.00 mm ([review](https://github.com/mkinney/CamCraftLabs/pull/1252#issuecomment-8047944403), [review](https://github.com/mkinney/CamCraftLabs/pull/1252#issuecomment-8048578162)). It also judged the wall by the ball, and missed 124 and 136 steps.
- *One more arc of a rim that is found.* On the plugin's coarse STEP mesh the slant of a few measures took a rim of 3.125 mm to 3.23 mm.
- *A lower `WALL_BALL_SHARE`.* It tells a wall from a ray along a rib or across an edge, for every rule.

**Known limits.** The limits of `past_a_plate` in CamCraftLabs#1203 hold here too: a shallow tray on a low ring looks like a wheel with an uneven rim, and a rim whose taller half is thinner looks like a cup. A rim on one face only is left to the earlier rule, which still takes the width of many low ones for a wall (CamCraftLabs#1322).

**Cost to change.** One file, `wall_var/wheel.rs`, and its call in `regions`. The tests are in `wall_var_fine_mesh.rs`; `wall_var_rim_sweep.rs` prints a sweep of wheels, low rims and cups to compare two commits.
