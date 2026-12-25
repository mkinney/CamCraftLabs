---
issue: 1255
summary: "A finding that lies exactly on a bound of its rule (the radius cluster reach, the sample-step ceil) no longer flips with the rounding of a turn"
---

## CamCraftLabs#1255 - Findings on a bound do not flip with the turn

**Decided.** Two bounds became robust to the rounding of a turn. The cluster reach of the inside
radii (`crates/machinability/src/corners.rs`) reads a distance at the reach, within 1e-9 mm, as
not near: two corners exactly at the cut stay two findings. The sample-step ceil
(`crates/machinability/src/geom.rs`, `steps`) subtracts 1e-9 from the side-over-spacing ratio
before the ceil, so a side that is a whole number of spacings takes that many steps at every turn.

**Why.** Both faults are the ones CamCraftLabs#1255 names, and both are bounds that clean sizes
land on exactly. The two corner radii of `snap_root_ok`, `snap_root_sink` and `snap_root_thick`
are 3.0 mm apart and the cluster reach is `4 r + 1` = 3.0 mm at r 0.5: straight, the distance is
exactly 3.0 and the pair stays two findings; turned 17 or 62 degrees the same distance computes
as 2.9999999999999996 and the pair merged into one finding of each rule. The hexagon plate of the
issue has sides of 50.0 mm and a spacing of 1.0 mm: straight, a side is exactly 50 spacings;
turned, the ceil of 50.000000000000007 gave 51 steps, the sample grid respaced, the median probe
of the shelf face moved from the 6.00 mm pocket floor to the 20 mm top, and the MACH-THIN-WALL of
the shelf was lost at -1e-12, 7, 45 and 73 degrees. A turn of -1e-12 degrees is enough for both,
so the last bit of the arithmetic decides; the tests `the_snap_root_corner_radii_keep_their_place_
at_every_turn` and `the_hexagon_shelf_keeps_its_thin_wall_at_every_turn` fail on `main` and pass
with the fix. The straight answers of the stored parts do not change: the whole machinability and
machinability-plugin test suites pass, and a side that is exactly a whole number of spacings took
that many steps before as well.

**Dropped.** An area-weighted median of the thickness probes, which would make the hexagon shelf
stably 20 mm and lose the finding at every turn: it changes the straight answer and drops the real
6 mm region under the pocket. A smaller quantile instead of the median: it would flag faces that
carry a thin sliver nowhere near its median, on parts that are right today. Making the probe
selection itself representative is a separate concern from the bound flipping, and the issue asks
for the bound. The other items of CamCraftLabs#1255 stay out of this PR: the kite's odd-angle
notes at a turn and the gusset's hole and slot live in the part frame of CamCraftLabs#1217, which
is not merged, and `main` has no frame to measure them in; they belong to that PR or to a follow-up
after it lands.

**Cost to change.** The two slacks are constants at the two bounds; a different slack or a
different tie direction (a distance at the reach clustering) is a one-line change each, and the
two tests above are the guard.
