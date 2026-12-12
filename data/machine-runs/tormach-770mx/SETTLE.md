# 770MX runs settled against nc-sim (CamCraftLabs#174)

Filled in after the run records of `lane/nc-sim-machine/` are in this folder
(how to run and record them: `lane/nc-sim-machine/RUN-SHEET.md`). Copy each line of
`cargo run -p nc-sim -- settle --machine tormach-770mx` into the table. The readers here
take only `.toml` files, so this file changes no result.

Main commit: ______  Date: ______  `settle` exit code: ______

| # | Program | Record file | settle says (agrees / explained / open) | If not "agrees": the difference, and its fix or cited fact (document, `p. N`) |
|---|---|---|---|---|
| 01 | `01-retract-spindle.nc` | | | |
| 02 | `02-x-travel.nc` | | | |
| 03 | `03-y-travel.nc` | | | |
| 04 | `04-z-travel.nc` | | | |
| 05 | `05-g0-no-axis.nc` | | | |
| 06 | `06-g41-d0.nc` | | | |
| 07 | `07-g54-1-p501.nc` | | | |
| 08 | `08-g73-peck-gap.nc` | | | |
| 09 | `09-g83-peck-gap.nc` | | | |
| 10 | `10-part-a-square-pocket.nc` | | | |
| 11 | `11-part-b-round-pocket.nc` | | | |

Done when `settle` exits 0 and `cargo test -p nc-sim --test run_records` passes on the
real records.
