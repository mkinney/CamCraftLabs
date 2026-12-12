# 770MX run sheet (CamCraftLabs#99)

Eleven programs, run in this order. Each program has the result that `nc-sim` expects.
Your job: run it, write down what the control did, and compare. Nine programs are air
cuts. Two make a part (6061 stock, 1.5 x 1.5 x 0.75 in).

## Before the first run

- Home the machine. Load the 1/4 in end mill as **T31** (PathPilot asks at `M6`).
- **G54 at the stock top, front-left corner.** Touch off X, Y and Z there. Measure H31.
- Every program starts with `G53 G0 Z0`: Z must go **up** to the machine Z0. Run 01 first
  and watch the Z DRO. If Z goes down, hit feed hold and stop. Tell us before you go on.
- Air cuts stay 1 in or more above the stock top. Parts go down to 0.100 in only.
- **First run of each program: Feed Rate Override and Maxvel Override both at 25 percent.**
  The feed override does not slow `G0` rapids (UM10587 0626A p. 158); the maxvel override
  does (p. 160). Programs 02 to 04 go out by rapid, so the feed override alone is not
  enough. Hand on feed hold. Stop at the first thing you did not expect.
- **Air cuts (01 to 09): run each accepted program again at 100 percent** (select **Feed
  100%** and **Maxvel 100%**), only after its slow run did what you expected. Record this
  second run: the cycle time of nc-sim is for 100 percent, so a time at 25 percent cannot
  be compared with it. You can read the DRO values (02 to 04, 08, 09) in the slow run,
  where they are easier to see; then say so in `notes`.

## Order

| # | Program | nc-sim says | Watch |
|---|---|---|---|
| 01 | `01-retract-spindle.nc` | accepted | Z goes up; spindle runs 3 s; tool prompt text |
| 02 | `02-x-travel.nc` | accepted | X DRO 3.0000 at the far end, 0.0000 after |
| 03 | `03-y-travel.nc` | accepted | Y DRO 2.5000 at the far end, 0.0000 after |
| 04 | `04-z-travel.nc` | accepted | Z DRO 3.0000 at the top, 2.0000 after |
| 05 | `05-g0-no-axis.nc` | refused: G0 with no axis word (`NS-AXIS-MISSING`) | alarm on the `G0` line, or it runs on |
| 06 | `06-g41-d0.nc` | refused: G41 with a zero D (`NS-COMP-D`) | alarm on `G41 D0`, or it runs on |
| 07 | `07-g54-1-p501.nc` | refused: P501 is outside 1 to 500 (`NS-G541-P`) | alarm on `G54.1 P501`, or it runs on |
| 08 | `08-g73-peck-gap.nc` | accepted; rise 0.010 in after a peck | Z at the top of each rise |
| 09 | `09-g83-peck-gap.nc` | accepted; rapid stops 0.010 in above the last depth | Z where each rapid down stops |
| 10 | `10-part-a-square-pocket.nc` | accepted | chips, sound, the pocket floor |
| 11 | `11-part-b-round-pocket.nc` | accepted | chips, sound, the pocket floor |

The 0.010 in gap is the `rs274` value, not a PathPilot fact. Read the real number off
the DRO at each peck. Every program also gives the note `NS-TOOL-POCKET`: T31 is not in
the 10 pockets of the changer, so you load it by hand. That is expected.

## Write down, for each program

To write by hand at the machine, print `data/machine-runs/tormach-770mx/SHOP-LOG.md`.

1. **Accepted or alarm.** Copy the alarm text word for word, with the line it names.
2. **Cycle time.** Read it from the control if it shows one (`control`), else use a
   stopwatch from cycle start to the end (`stopwatch`). Say which. Write where the two
   sliders were in that run (`feed_override_percent`, `maxvel_override_percent`): 100 for
   an air cut. Parts 10 and 11 are cut once; write the overrides you used (their time is
   not compared). If you moved a slider during the run, say so in `notes`.
3. PathPilot version and the date.
4. The machine's serial starts with **MF** (owner, 2026-12-11, CamCraftLabs#173), so the
   blank records already say `serial_prefix = "MF"`. Compare it with the serial plate once,
   before run 01. If the plate says otherwise, stop and tell us: the machine file declares
   MF and has the MF column of `docs/nc-sim-770mx-manual-values.md` (spindle minimum, feed
   limits), and a record that names another prefix fails the test.
5. What the program headers name. Programs 02 to 04: the DRO reading at the far end (02,
   03) or at the top (04). Parts 10 and 11, with calipers and a depth gauge: pocket X and
   Y, the wall from the stock edge to the pocket wall (10), diameter and centre X and Y
   (11), depth (both); the centre is the gap from the G54 edge to the pocket edge plus
   half the diameter. Write the value, the unit, the instrument and its resolution (the
   smallest step it reads). For 02 to 04 read the DRO in G54 at the far end of the move
   (not after the last retract), and keep the `checks = "path.…"` line of the blank record:
   the reading is compared with the simulated path, and an accepted run without it is open.
6. Programs 08 and 09: the peck gap off the DRO, with the DRO's last digit as its
   resolution. Keep `checks = "cycles.peck_clearance"` from the blank record: the test and
   `nc-sim settle` compare the gap with the machine file, and an accepted run of 08 or 09
   without it is open. More than one resolution step apart is a difference.
7. Anything odd, in `notes`.

Save each filled record as `data/machine-runs/tormach-770mx/<date>-<nn>-<name>.toml`.
A run that differs from `nc-sim` (accepted or refused, a DRO reading of 02 to 04, or a peck
gap) is still a good
record: fill `difference` only when you know the cited fact, with its document and
printed page (`p. N`); the reader refuses a real record whose `difference` names no page.
Until then, do not commit the record (the test below needs a `difference` for each run
that differs): post it as a comment on CamCraftLabs#173 (a closed issue still takes
comments), with the open question in `notes`, and commit it once `difference` is known.
Records that agree go in through a pull request. Check the records with
`cargo test -p nc-sim --test run_records`. See what is still open, program by program,
with `cargo run -p nc-sim -- settle --machine tormach-770mx`; it exits 0 only when every
program has a real record that agrees or is explained (CamCraftLabs#174). Compare the
air-cut cycle times with nc-sim (±10%) with
`cargo run -p nc-sim -- runs --machine tormach-770mx`. An air cut whose time is outside
the band needs either `cycle_time_difference = "<why, with the cited cause>"` in its
record, or a `[motion]` calibration value in `machines/tormach-770mx.toml` whose `source`
names the record path (`docs/nc-sim.md`, "Cycle time against the owner's runs").

## Blank records

Fill the empty values. Remove the `#` before `cycle_time_s`, `cycle_time_source` and the two
override lines when the program ran. A refused program has no cycle time.

```toml
# 01
date = ""                 # YYYY-MM-DD
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/01-retract-spindle.nc"
result = ""               # accepted or refused
alarm_text = ""           # exact text when refused
# cycle_time_s = 0.0
# cycle_time_source = "control"   # control or stopwatch
# feed_override_percent = 0       # the sliders of the timed run: 100 for an air cut
# maxvel_override_percent = 0
notes = ""               # the tool change prompt text, word for word (header 01 names it)
```

```toml
# 02
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/02-x-travel.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "X DRO at the far end (nominal 3.0000)"
value = 0.0
unit = "in"
instrument = ""           # control DRO
resolution = 0.0          # the smallest step the DRO reads
checks = "path.x_max"
```

```toml
# 03
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/03-y-travel.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "Y DRO at the far end (nominal 2.5000)"
value = 0.0
unit = "in"
instrument = ""           # control DRO
resolution = 0.0          # the smallest step the DRO reads
checks = "path.y_max"
```

```toml
# 04
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/04-z-travel.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "Z DRO at the top (nominal 3.0000)"
value = 0.0
unit = "in"
instrument = ""           # control DRO
resolution = 0.0          # the smallest step the DRO reads
checks = "path.z_max"
```

```toml
# 05
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/05-g0-no-axis.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
difference = ""           # only with the cited fact
notes = ""
```

```toml
# 06
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/06-g41-d0.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
difference = ""
notes = ""
```

```toml
# 07
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/07-g54-1-p501.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
difference = ""
notes = ""
```

```toml
# 08  (peck gap: write the Z after each rise in notes, and the gap in a measurement)
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/08-g73-peck-gap.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "G73 peck gap"
value = 0.0
unit = "in"
instrument = ""           # for example control DRO
resolution = 0.0          # the smallest step it reads, in unit
checks = "cycles.peck_clearance"
```

```toml
# 09
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/09-g83-peck-gap.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "G83 re-entry gap"
value = 0.0
unit = "in"
instrument = ""
resolution = 0.0
checks = "cycles.peck_clearance"
```

```toml
# 10
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/10-part-a-square-pocket.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "pocket X (nominal 0.900)"
value = 0.0
unit = "in"
instrument = ""
resolution = 0.0

[[measurement]]
name = "pocket Y (nominal 0.900)"
value = 0.0
unit = "in"
instrument = ""
resolution = 0.0

[[measurement]]
name = "pocket depth (nominal 0.100)"
value = 0.0
unit = "in"
instrument = ""
resolution = 0.0

[[measurement]]
name = "wall, stock edge to pocket wall (nominal 0.300 per side)"
value = 0.0
unit = "in"
instrument = ""           # for example calipers
resolution = 0.0
```

```toml
# 11
date = ""
pathpilot_version = ""
serial_prefix = "MF"        # the shop's machine is MF (owner, CamCraftLabs#173, 2026-12-11)
program = "lane/nc-sim-machine/11-part-b-round-pocket.nc"
result = ""
alarm_text = ""
# cycle_time_s = 0.0
# cycle_time_source = "control"
# feed_override_percent = 0
# maxvel_override_percent = 0
notes = ""

[[measurement]]
name = "pocket diameter (nominal 0.800)"
value = 0.0
unit = "in"
instrument = ""
resolution = 0.0

[[measurement]]
name = "pocket depth (nominal 0.100)"
value = 0.0
unit = "in"
instrument = ""
resolution = 0.0

[[measurement]]
name = "pocket centre X from the G54 edge (nominal 0.750)"
value = 0.0
unit = "in"
instrument = ""           # for example calipers
resolution = 0.0

[[measurement]]
name = "pocket centre Y from the G54 edge (nominal 0.750)"
value = 0.0
unit = "in"
instrument = ""           # for example calipers
resolution = 0.0
```
