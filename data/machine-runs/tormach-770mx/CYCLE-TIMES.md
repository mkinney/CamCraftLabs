# Cycle time against the timed air cuts: owner results (CamCraftLabs#178)

The owner fills this in after the air cuts 01 to 09 of `lane/nc-sim-machine/RUN-SHEET.md`
are recorded in this folder. The record (`<date>-<nn>-<name>.toml`, with `cycle_time_s`
and `cycle_time_source`) is the source; this table is the owner's summary of
`cargo run -p nc-sim -- runs --machine tormach-770mx`. Band: ±10% of the recorded time
(`docs/decisions/121-nc-sim-cycle-runs.md`). The estimate is for 100 percent feed and
maxvel override: a record must state `feed_override_percent = 100` and
`maxvel_override_percent = 100`, or its row fails (`docs/decisions/173-run-overrides.md`).

Machine: Tormach 770MX · PathPilot version: ______ · Date: ______

| # | Program | Record file | Recorded (s) | nc-sim (s) | Within ±10%? | If not: explained or calibrated |
|---|---|---|---|---|---|---|
| 01 | retract-spindle | | | | | |
| 02 | x-travel | | | | | |
| 03 | y-travel | | | | | |
| 04 | z-travel | | | | | |
| 05 | g0-no-axis | | | | | |
| 06 | g41-d0 | | | | | |
| 07 | g54-1-p501 | | | | | |
| 08 | g73-peck-gap | | | | | |
| 09 | g83-peck-gap | | | | | |

"Explained" means the record has `cycle_time_difference`; "calibrated" means a `[motion]`
value in `machines/tormach-770mx.toml` has `basis = "calibration"` and names that record
in `source` (`docs/nc-sim.md`, "Cycle time against the owner's runs").

`nc-sim runs` exit code: ______ · Notes: ______
