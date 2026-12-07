# cl-check multiaxis: simultaneous 4/5-axis gouge and collision check

First slice of CamCraftLabs#23. `cl-check multiaxis` checks a posted program with simultaneous rotary moves, in Rust, with no container and no external oracle. The geometry runs on [parry3d](https://crates.io/crates/parry3d) (Apache-2.0).

```sh
cargo run --release -p cl-check -- multiaxis --case pilot/clcheck/multiaxis/case.toml
cargo run --release -p cl-check -- multiaxis --case <case.toml> --format text|markdown|json
```

Exit status is 0 with no finding, 1 with a finding, 2 on an error.

## What it does

1. **Kinematics** (`multiaxis/kin.rs`). Reads the rotary axes of a CamCraft machine definition (`.mch`, the `kinematics.default.parts` tree). A rotary with a `head` part below it turns the tool (head side); any other turns the work (table side). That gives the three layouts: head-head, head-table, table-table (`Kinematics::layout`).
2. **Program** (`multiaxis/program.rs`). Reads G0 and G1 with X, Y, Z and the machine's rotary letters (G20/G21, G90/G91, operation comments). Each move is a waypoint with its NC line and the state before it, when known.
3. **Poses** (`multiaxis/kin.rs`, `interp.rs`). A waypoint becomes tool poses (tip and axis in the part frame). Between two waypoints the tip moves in a straight line and each rotary turns linearly in its own angle, which is what a control does; the axis is the one of the interpolated angles. The number of steps bounds the chord error of the far end of the tool assembly (`L t^2 / 8 <= tolerance`, so the angle step is at most `sqrt(8 tolerance / L)`) and the step of the tip.
4. **Checks** (`multiaxis/check.rs`, `shapes.rs`). At each pose:

   | Finding | Test | Severity |
   |---|---|---|
   | `gouge` (`CLCHECK-MA-GOUGE`) | flutes inside the part mesh by more than `gouge` | will fail |
   | `holder_part` (`CLCHECK-MA-HOLDER-PART`) | shank or holder closer than `clearance` to the part | unsafe |
   | `holder_stock` (`CLCHECK-MA-HOLDER-STOCK`) | shank or holder closer than `clearance` to the uncut stock | costly (the stock is not simulated, so earlier cuts may have cleared it) |
   | `fixture_touch` (`CLCHECK-MA-FIXTURE`) | flutes, shank or holder closer than `clearance` to a fixture | unsafe |

   Poses of one block that give the same finding are merged into one, at the NC line, with the worst depth and its pose.
5. **Report** (`multiaxis/report.rs`). A brief text form and the shared finding form of CamCraftLabs#34.

## Case file

TOML (`pilot/clcheck/multiaxis/case.toml`): `machine` (`.mch`), `nc`, `part` (closed OBJ), `[tool]` (the names of CamCraft's tool entity: `kind`, `diameter`, `corner_r`, `flute_len`, `shank_d`, `shank_len`, `holder_d`, `holder_len`), `[tolerance]` (`gouge`, `clearance`, `chord`, `max_step`, `budget`), an optional `[stock]` and any number of `[[fixture]]`. A solid is a `box` (`min`, `max`), a `cylinder_z` (`base`, `radius`, `height`) or an `obj` (`file`). Paths are relative to the case file.

## Conventions and assumptions

- **Sign and order.** The sign is CamCraft's `tool_rh` default: a plus angle turns the tool right-handed about the rotary `axis` relative to the part. The tool axis is `(table rotaries, nearest the tool first) (head rotaries, nearest the base first) Z`: for A over B on the head it is `Rx(A) Ry(B) Z`, which the indexed catalog case confirms (A33.69 B25.659 gives the CL axis (0.433, -0.5, 0.75), CamCraftLabs#22). The table-side order is derived, not yet checked against a posted table-table program.
- **Program frame.** With tool centre point control (`controller.rtcp true`, or a leaning head-side axis when the key is absent, as CamCraft infers it) X, Y, Z are part-frame tip positions. Without it, only table-side rotaries are supported: the work turns about the rotary `pivot` (a child without `pivot` takes its parent's plus its `offset`), and the part-frame tip is the program point turned back. A work-turning rotary with no `rtcp` statement is refused, because the frame depends on the control. A head-side rotary without `rtcp` is refused.
- **Rotary words.** Each rotary turns linearly in its program value between two waypoints, so C350 to C10 goes the long way round. That is the linear-axis mode of most controls; a control in a shortest-path rotary mode would differ.
- **Frame codes.** G68, G68.2, G51, G51.1, G52, G92, G92.2 and G92.3 change how X Y Z are read; the reader refuses them by name. G69, G50, G50.1 and G92.1 (cancels) are accepted. G49 and plain G43 end tool centre point control; G43.4 and G43.5 start it (assumed on at the start). On a machine with `rtcp`, a move that names X, Y or Z while control is off is refused. A rotary-only move while it is off reads (posted programs do this between `G49` and `G43.4`) but yields no waypoint, and the start of the first move after `G43.4` is unknown.
- **Rapids.** The path of a rapid between two poses is assumed straight in the tip and linear in the angles; a finding on a rapid says so. A move with an unknown start (the first one, or after G28/G53) is checked at its end pose only.
- **Arcs, canned cycles, G93.** G2/G3 and canned cycles are refused by name. G93/G94 words are ignored (only positions matter).
- **Bull-nose.** The corner is a core cylinder (radius `diameter/2 - corner_r`) below the corner height and the full body above it; the sliver between them is not modelled.
- **Depth.** The depth of a gouge is the larger of the parry contact depth and, for probe points on the flute axis that are inside the closed part mesh, their distance to the surface (the radius is not added: a tip touching a floor must read about zero). The contact depth alone stops growing when the axis crosses the surface and misses a tool wholly inside the part. The depth is an estimate for ranking, not an exact penetration; a finding exists when it is above `gouge`.
- **Precision.** parry3d works in `f32`; the poses are computed in `f64` and rounded when they enter parry. Keep `gouge` and `clearance` at 0.005 mm or more.

## Run time and a bounded check

Measured in release mode on the stand-in part (an own cylinder mesh of 80 000 triangles, far finer than the catalog part) with CamCraft's `five-axis.nc` (3 511 moves): 17 269 poses at the defaults (0.01 mm chord, 1 mm tip step), 8.4 s, so about 0.5 ms for a pose. The findings of that run mean nothing (the stand-in is not the catalog part).

`[tolerance] budget` (default 2 000 000 poses) bounds a run: when the program needs more poses, the chord tolerance and the tip step are grown together (factor 1.25 for each try) until it fits, and the report prints the factor. A budget that cannot be met is an error. A pre-merge lane can set `budget` for a time (about 2 000 poses a second on a part of 80 000 triangles: a budget of 100 000 is under a minute) and run the full budget in a scheduled lane. The coarse run keeps the larger faults (a seeded tilted gouge is caught at a budget of 30 poses in the tests) and can miss a sliver; a report with a factor above 1 is a bounded check, not a proof.

## Seeded faults

On the own sample case (a 6 mm ball-nose tool tilted away from a wall block, a clamp beside it), tests in `multiaxis/check_tests.rs` seed three faults into the program and require the finding at the line that holds them, and nothing before it:

| Fault | The change | Finding |
|---|---|---|
| Tilted gouge | `A20.` for `A-20.`: the lean goes into the wall | `gouge`, flutes against the part, at the cutting line |
| Holder touch | A-5 with the tip moved to keep the ball off the wall: the flutes clear, the holder does not | `holder_part`, at the cutting line, and no gouge |
| Fixture touch | the cut runs on to X30, into the clamp at X32 | `fixture_touch` at the cutting line; the retract rapid after it is marked as a rapid |

The clean program has no finding.

## Not done in this slice

See the PR body. In short: the catalog cases with a part mesh (`five-axis`, `indexed`, `wrapped`) were not run through the gouge check (their meshes are not used here; the reader and the kinematics were run on the programs of `five-axis` and `indexed` only, `wrapped` not at all), the spindle body of the machine, head-side machines without tool centre point control, arcs with a tilted axis, the table-table sign convention against a posted program, and the CI lane.
