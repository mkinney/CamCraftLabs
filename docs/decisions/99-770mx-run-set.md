---
issue: 99
summary: "770MX run set: eleven programs with safe-retract and no-deep-air-cut rules pinned by tests, values from the first real run only, TOML run record with a required `difference` when the machine and nc-sim disagree"
---

# 99: the 770MX run set and the run record

Refs CamCraftLabs#99, #172. Critical because the programs are machine output that a person
runs, and the record is a format that later work (#174) reads.

## Decided

- **Safety of the programs.** Each program starts with the safe state line and `G53 G0 Z0`.
  An air cut never goes below Z1.0 (G54 at the stock top). A part never goes deeper than
  0.100 in. A test pins each rule (`crates/nc-sim/tests/machine_set.rs`). `G53 G0 Z0` as
  "up" is the usual PathPilot machine zero, but no fact in `data/ncfacts` says it: program
  01 is the owner's check and the run sheet says to stop if Z goes down.
- **Values.** Spindle and feeds are the first real run's (`support/testpart/part.toml`,
  #107). Travel moves are within half of the machine-file travel, which is itself
  probably twice the real value. No other number was invented.
- **The three disputed refusals** (`G0` alone, `G41 D0`, `G54.1 P501`) are followed at once
  by a cancel and have no move between, so a control that accepts them still moves nothing.
- **Record format.** TOML, one file for each run in `data/machine-runs/tormach-770mx/`.
  Fields: date, PathPilot version, program, result (accepted or refused), alarm text,
  cycle time with its source, measurements with their instrument, and `difference`.
  A run that differs from the simulator needs a non-empty `difference`, else the test fails.
  The alarm text is not compared (the simulator cites a manual, the control has its own words).
  An optional `cycle_time_difference` (added by CamCraftLabs#178) explains a timed air
  cut outside the cycle-time band; see `121-nc-sim-cycle-runs.md`.
  `sample = true` marks an example.

## Dropped

- A cycle-time comparison: nc-sim has no time model yet (CamCraftLabs#121).
- G73/G83 holes in the parts: the only tool is a 3-flute end mill, so the peck cycles
  are air cuts.
