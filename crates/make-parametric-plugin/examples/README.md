# Make Parametric: two worked examples

Each example is a small part built from SolidCraft commands (the `design` list of its JSON file).
CI runs both, with the coverage cases, through SolidCraft headless 0.67.0
(`ci/coverage_check.py`, step "Coverage sweep" of `.github/workflows/make-parametric-plugin.yml`).
The runner scans the part, applies the parameters below and checks that the part is unchanged.
It then sets each parameter to its new value and checks that the part measures like the one drawn
with the new numbers (the `reference` list): body count, volume, bounding box, and the radii of
its cylindrical faces. The measured values below are from that CI run.

## bracket.json: an angle bracket

A plate 80 x 50 x 8 with an upright 80 x 8 x 40 joined along one edge. It has two rows of through
holes, each a rectangular pattern of 4 at 20 mm, and its two free corners are rounded R5.

The scan groups equal numbers of one kind. The two holes' diameters make one group, and so do the
two patterns' quantities and the two spacings. One parameter changes both rows.

| parameter | follows | before | after |
|---|---|---|---|
| `bolt_clearance` | Hole1 and Hole2: Diameter | 6.6 mm | 9 mm |
| `holes_per_row` | Row1 and Row2: Quantity | 4 | 3 |
| `hole_pitch` | Row1 and Row2: Spacing | 20 mm | 25 mm |
| `corner_radius` | Corners: Radius | 5 mm | 8 mm |
| `upright_height` | Upright: Height | 40 mm | 55 mm |

| measured | before | after (= the bracket drawn with the new numbers) |
|---|---|---|
| volume | 55 324.595 mm³ | 63 926.620 mm³ |
| bounding box | 80 x 50 x 48 | 80 x 50 x 63 |
| cylinder radii | 8 x 3.3 (holes), 2 x 5 (corners) | 6 x 4.5 (holes), 2 x 8 (corners) |

## knob.json: a turned knob

A profile revolved about Z: a head D40 x 15 and a stem D16 up to 25. The head's top edge is
chamfered 1.5, and the stem has a bore D4 x 8.

| parameter | follows | before | after |
|---|---|---|---|
| `edge_chamfer` | Edge: Distance | 1.5 mm | 2.5 mm |
| `bore_dia` | Bore: Diameter | 4 mm | 5 mm |
| `bore_depth` | Bore: Depth | 8 mm | 12 mm |

| measured | before | after (= the knob drawn with the new numbers) |
|---|---|---|
| volume | 20 621.807 mm³ | 20 248.219 mm³ |
| bounding box | 40 x 40 x 25 | 40 x 40 x 25 |
| cylinder radii | 2 (bore), 8 (stem), 20 (head) | 2.5 (bore), 8, 20 |

The revolve's Angle (360 deg) is found too, but it is not changed here. The profile is drawn
without sketch dimensions, so the head and stem sizes are not inputs. A dimensioned sketch makes
them inputs: see case 29-sketch-linear in the crate README.

## What does not follow

Only the inputs of features and the driving sketch dimensions are model parameters in SolidCraft
0.67. Positions are not: a box's corner, a hole's `position`, and the points that pick edges and
faces. In the bracket, the upright stands on the plate at z = 8 whatever the plate's thickness,
so the plate's height is left out of this example.
