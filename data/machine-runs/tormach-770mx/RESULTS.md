# 770MX first runs: results (CamCraftLabs#99)

The owner fills in one row per program after running the set in
`lane/nc-sim-machine/` (order and what to watch: `lane/nc-sim-machine/RUN-SHEET.md`).
Each run also gets its record file here, from the blank records at the end of the run sheet.

PathPilot version: ______  Date: ______  Serial plate starts with MF: yes / no

| # | Program | nc-sim says | Machine did (accepted / alarm text) | Same? | Record file |
|---|---|---|---|---|---|
| 01 | `01-retract-spindle.nc` | accepted | | | |
| 02 | `02-x-travel.nc` | accepted, X 3.0000 | | | |
| 03 | `03-y-travel.nc` | accepted, Y 2.5000 | | | |
| 04 | `04-z-travel.nc` | accepted, Z 3.0000 | | | |
| 05 | `05-g0-no-axis.nc` | refused (`NS-AXIS-MISSING`) | | | |
| 06 | `06-g41-d0.nc` | refused (`NS-COMP-D`) | | | |
| 07 | `07-g54-1-p501.nc` | refused (`NS-G541-P`) | | | |
| 08 | `08-g73-peck-gap.nc` | accepted, rise 0.010 in | | | |
| 09 | `09-g83-peck-gap.nc` | accepted, gap 0.010 in | | | |
| 10 | `10-part-a-square-pocket.nc` | accepted | | | |
| 11 | `11-part-b-round-pocket.nc` | accepted | | | |

Check the records: `cargo test -p nc-sim --test run_records`.
What is still open: `cargo run -p nc-sim -- settle --machine tormach-770mx`.
