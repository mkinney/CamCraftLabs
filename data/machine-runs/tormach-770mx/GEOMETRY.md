# Machine geometry for the collision check: owner results (CamCraftLabs#121)

The owner fills this in after measuring the 770MX, following the checklist in
`docs/nc-sim-770mx-manual-values.md`, section "Geometry for the collision check", items 1 to 5.
All values are in machine coordinates (G53, Z at the spindle nose), in inches.
Each measured value then goes into `machines/tormach-770mx.toml` with
`basis = "calibration"` and this file (with the row) as its `source`. Leave a row blank if it
was not measured: the check then stays "not simulated" for that solid.

Machine: Tormach 770MX · Measured by: ______ · Date: ______

| # | Solid | Value | Expected from the documents | Measured | How measured |
|---|---|---|---|---|---|
| 1a | Table (`moves_with = "table"`) | corner X/Y under the spindle axis, one corner | X-6 Y-7.75 | | |
| 1b | Table | opposite corner X/Y | X20 Y0.25 | | |
| 1c | Table | spindle nose to table top at `G53 Z0` | 13.75 (or 12.75, see the clearance conflict) | | |
| 2a | Column (`moves_with = "spindle_xy"`) | face distance from the spindle axis, +Y side | 8.6 (UM10587 p. 33) | | |
| 2b | Column | width in X from the spindle axis (both sides) | not in manual | | |
| 2c | Column | Z span (bottom and top) | not in manual | | |
| 3 | Head (`moves_with = "spindle"`) | box around the spindle axis from the nose up (X, Y, Z) | not in manual | | |
| 4 | Enclosure (`moves_with = "spindle_xy"`) | walls the table can reach, from the spindle axis | not in manual (ML drawing 54362: 79.9 cm and 61.6 cm) | | |
| 5 | Tool envelope (`--tool-envelope`) | tool diameter, tool length, holder diameter, holder length (with the 2 mm flange gap, UM10587 p. 106) | per job | | |

Check after the values are in the machine file, from the repository root, with the job's
setup (row 5 and the work offset the control shows):
`cargo run -p nc-sim -- <program.nc> --machine tormach-770mx --format json --work-offset X,Y,Z --start-position X,Y,Z --tool-envelope D,L,HD,HL`.
Until rows 1 to 4 are all filled, `collision.status` stays `not_simulated` and names the
missing solids. A program with M6 is never reported clear (no fact gives the change motion).

Notes: ______
