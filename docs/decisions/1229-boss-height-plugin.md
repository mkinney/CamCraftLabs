---
issue: 1229
summary: "The plugin's STEP path gives the whole height of a boss with a rounded top: the file's own edge normal decides where a top fillet starts, and a round given as a B-spline is counted; the medallion says 1.6 mm, not 0.6 mm"
---

## CamCraftLabs#1229 - Bosses with rounded tops in the plugin

**Decided.** The height walk of `MOLD-BOSS` in `crates/mold/src/boss_height.rs` changed in three
places. First, the test for a hollow round at an edge (the fillet at the foot of a post) now reads
the edge normal the STEP file itself writes, through `crate::edge_normals::normal_on` (CamCraftLabs#1081),
and only falls back to the nearest mesh triangle where the file writes no normal. Second, a face
whose kind is neither `torus`, `cone` nor `sphere` can still close a boss: when its mesh points lie
on a circle about the boss axis within 0.15 mm (a least-squares circle fit, the Kåsa normal
equations as in `topo::fit_sphere`), it counts as a round. A round whose torus would cross itself
(the round half the boss radius or deeper) is written by SolidCraft as a B-spline, not a toroidal
surface, and it now counts to the top like any other round. Third, only a sharp edge can be the
inside corner where the walk stops; at a tangent edge the hollow test alone decides.

The regression fixtures are `data/mold/round-tops/`, made by `tools/mold-parts/make_round_tops.py`
with headless SolidCraft, each part straight and turned 30° with its pull: the 132 audit parts
(radii 3–12 mm, heights 1.6/5/10 mm, rounds 0.5–2 mm, on a 4 mm plate) and 12 parts of larger
bosses (radii 6–20 mm, rounds 3–11.7 mm, one with a post on it). The plugin's own test path checks
the medallion says 1.6 mm high.

**Why.** The audit of the issue read the medallion from its STEP file through the plugin and got
0.6 mm. On main, exactly 17 of the 132 audit parts fail, each short by the round. The coarse mesh of
the STEP reader puts its vertices up to the deflection (0.1 mm) off the surface, so the nearest
triangle at the top edge of the medallion leans (0.671 against a mean of 0.620) and reads as the
steep, leaning normal of a hollow post foot, stopping the height walk; the file's own edge normal is
exact and does not. That explains 3 of the 17 (radius 12, rounded 1, straight). The other 14 are
rounds of half the boss radius and more (10 of 1.5 and 2 mm on a 3 mm boss, 4 of 2 mm on a 4 mm
boss), whose tori touch or cross themselves and arrive as B-spline faces (`kind == "other"`), which
the height walk did not take.

The tolerance of 0.15 mm is one and a half times the deflection. On 1600 SolidCraft exports (radius
5 to 150 mm, four angles) the mesh points lie up to 0.1136 mm off the fitted circle: the deflection
of 0.1 mm, and a little more because the fitted circle moves towards the points that are off. That
distance grows with the boss up to about 13 mm radius and then stays. With 0.05 mm the B-spline
rounds fail from 12 mm diameter on, and with 0.11 mm some fail from 26 mm diameter on.

At a tangent edge the exact normals give no direction, so the inside-corner test fell back to the
mesh, where a leaning triangle made a corner of the start of a round: a boss of radius 20, 3.2 mm
high, rounded 3 and turned 30°, was 0.2 mm high. All 1600 exports give their whole height with the
change, and a post on a rounded boss (288 exports, with no foot fillet, a half and a full one) does
not raise it.

**Dropped.** Patching or replacing the STEP reader of `machinability` (the spindle-torus B-spline
export is the writer's shape, and the reader's mesh is faithful to it; the height walk can take the
shape as it comes). Chamfer fixtures: the audit's chamfer row was right and CamCraftLabs#1112
already covers chamfered tops. Reader-level JSON fixtures for the matrix: the plugin's STEP path is
what the issue is about, so the tests go through `moldability_plugin::check` and
`moldability_plugin::read_step`. Rotating the parts with a python torus generator instead of
SolidCraft: the SolidCraft export is the faithful fixture, as the issue's parts are.

**Cost to change.** The hollow test trusts a file normal only where the file writes one; a writer
that writes a wrong normal would put the foot fillet back, and the mesh fallback would be needed
again with a tolerance of its own. The freeform test is a circle fit at 0.15 mm: a boss whose top
is a genuinely freeform dome, not a round about the axis, does not lie on one circle and keeps the
old behaviour, unless it is so small that it is within 0.15 mm of one; it must still be turned about
the axis and stay within the radius. The tolerance follows the readers' deflection, so a coarser
mesh needs a larger one. The constants are named in the module and would change with a new fixture
set.
