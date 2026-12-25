---
issue: 1284
summary: "the measures of a low foot ring under an even cup are left out of the wall regions of both rules of MOLD-WALL-VAR at every pull: across the side of the ring, or up through its tip -- from the tip face or from the floor over the ring -- so the cup of CamCraftLabs#1284 gives no finding while wheels and plates with a thick end keep theirs"
---

## CamCraftLabs#1284 - the width of a low foot ring is no wall at any pull

**Decided.** Each wall measure of `MOLD-WALL-VAR` is asked whether it is the width of a low foot ring under a cup (`rises::is_ring_measure`, whichever pull the part is read). Both rules leave such a measure out of their regions, as they do the heights of rims and ledges (`pairs.ledge`), and count it in the share over all measures. A measure is a ring measure in one of three ways:

- it is across the side of the ring (`ring_side`): past the plate that the ring stands on comes a thinner and taller wall of its own (`past`, `Past::Wall`) and the ring, from the plate to its tip, is lower than it is thick -- the ask `is_foot_ring` makes of a region at one measure. The way to the plate is the least chord of the side skin, square to the side and not turning with the pull;
- near an edge of a round side the least chord slants off the way to the plate, where it leaves the flat strip of the mesh it stands on. Then the normals of the skins beside the side are tried too (the floor above and the tip below are flat skins square to the side), when the side is lower than the measure is thick and the way ends within the measure (`ring_side`);
- it is up through the tip of the ring (`ring_column`), from the tip face or, read the other way, from the floor over the ring down to the tip: at each end of the least chord of the tip face the part ends into the recess air beside the ring; up from the recess the ray meets the plate, the ring is lower than it is wide, and beyond the plate -- read above any fillet at the floor -- stands a wall at most as wide as the ring and at least `END_SECTION` times as high as it is thick.

The rule reads no pull. The rim of a wheel and the thick end of a plate are no such ring: the rim of a wheel goes on through the plate as the same wall (`Past::Rim`), and past the end of a plate there is no recess and plate for the ray to read.

**Why.** The region-level `is_foot_ring` of CamCraftLabs#1230 judges a region only once it has one: on the plugin's coarse STEP mesh the ring measures of the 54 cups of CamCraftLabs#1284 slip past it three ways. At +Z the tip and floor-over-ring column measures (the height of the ring with the floor, up to 4.50 mm) keep their region through the section shortcut of `is_wall_earlier`. At 20 and 45 degrees the added rule keeps a land region of the same column measures: the inner fillet is the taper that leads them to the end (`led_to_the_end`), and the region is two or three samples wide, below any share. The band measures on the side of a ring 1.5 times as wide slant: near an edge of the band the least chord leaves the flat strip of the mesh at 30 degrees off the way to the plate, `past` finds no plate, and the measures chain into the region of the floor. Each way is a measure of the ring, so the ask is made of each measure where it is found, and not of a region that may never form. The 54 cups give no `MOLD-WALL-VAR` at +Z, 20 and 45 degrees at 1 and 2 mm now (`crates/moldability-plugin/tests/cups1284.rs`, and the fine mesh of `crates/mold/tests/cups1284.rs`); the wheel of CamCraftLabs#1194, the plain wheels and the plate with a thick end keep their findings at every pull (`wall_var_foot_ring.rs`, `wall_var_fine_mesh.rs`, `wall_var_wheel.rs` of both crates).

**Dropped.**
- *The region-level ask alone* (`is_foot_ring` extended): a region of two or three band measures passes by `led_to_the_end` without ever being asked, and `way_across` of a region turns with the pull.
- *The pull for the way to the plate*: the answer would turn with the pull, as the plain cups with a fillet did at 20 and 45 degrees (1.42 to 2.32 mm on a 1.5 mm wall).
- *A wall beyond the plate at most 0.9 times as wide as the ring* in `ring_column`: the mesh of the coarse STEP rounds the ring's tip a little wide of the wall above it; the lenient bound (at most as wide as the ring) keeps the cup's own wall (1.5 mm on a 3 mm ring, 11 % under the bound) out of mesh noise.
- *A change in `wheel.rs`*: the measures of a cup's ring fail `on_a_rim` there already, and the conservative direction keeps every finding a wheel has today.

**Cost to change.** `is_ring_measure`, `ring_side` and `ring_column` in `wall_var/rises.rs`, the `rings` set of `wall_var/regions.rs`, and the two test files `cups1284.rs`, of the plugin and of the mold crate.
