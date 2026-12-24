# cl-check multiaxis: simultaneous 4/5-axis gouge and collision check

CamCraftLabs#23 and #95. `cl-check multiaxis` checks a posted program with
simultaneous rotary moves, in Rust, with no container and no external oracle.
The engine lives in the fold-in crate `camcraft-clcheck`; this CLI adds the
text report and the shared finding form. The geometry runs on
[parry3d](https://crates.io/crates/parry3d) (Apache-2.0/MIT).

```sh
# The own sample case (a wall, a clamp and a tilted ball-nose tool).
cargo run --release -p cl-check -- multiaxis \
  --case crates/camcraft-clcheck/cases/case.toml

# CamCraft's own catalog cases, with their part meshes, projects and triage.
cargo run --release -p cl-check -- multiaxis-catalog \
  --cases pilot/clcheck/multiaxis/catalog.toml \
  --checkout <camcraft-checkout> \
  --triage pilot/clcheck/multiaxis/triage.toml
```

Exit status is 0 with no finding (or, for the catalog, with every finding
triaged), 1 with a finding or an untriaged/stale triage entry, 2 on an error,
and for one case 3 when there is no finding but a part was not checked: the
reader refused a line, or no move was read. In a catalog run such a case fails
the run (1). The moves before a refused line are checked and their findings are
shown; the output names the line from which nothing is checked.

The readers (this one, the 3-axis one and the lathe one) know a list of codes
and refuse every other by its line, because a code that is passed over in
silence can change the path: G10, G16, G41 and G42, G52, G92, macro and
subprogram calls (G65, G66, M97, M98, M198), a change from one work offset to
another, an address given twice, a corner radius or a chamfer in a straight
move, a letter that the reader does not use, also as the only one in its block
(`G01 W-5.`, a rotary word of an axis that the case does not have, except zero
in the 3-axis reader), and a line that ends with CR alone. A dwell (G4) is not a move: its X or
U is a time (`camcraft-clcheck/src/guard.rs`).

The readers do not know the control. A code that moves nothing on one control
is read only when it changes no path on the others in `data/ncfacts`: M10, M11,
M88 and G187 with no word but P1 to P3, and for a lathe also M41, M42 and M89.
In a milling program M41 and M42 (mirror image on GSK 218M) and M89 (a modal
cycle call on Heidenhain) are refused; this is a known limit.

## What it does

1. **Kinematics** (`multiaxis/kin.rs`). Reads the rotary axes of a CamCraft
   machine definition (`.mch`, the `kinematics.default.parts` tree). A rotary
   with a `head` part below it turns the tool (head side); any other turns the
   work (table side). That gives the three layouts: head-head, head-table,
   table-table (`Kinematics::layout`).
2. **Program** (`multiaxis/program.rs`). Reads G0 and G1 with X, Y, Z and the
   machine's rotary letters (G20/G21, G90/G91, operation comments). Each move
   is a waypoint with its NC line and the state before it, when known.
3. **Poses** (`multiaxis/kin.rs`, `interp.rs`). A waypoint becomes tool poses
   (tip and axis in the part frame). Between two waypoints the tip moves in a
   straight line and each rotary turns linearly in its own angle; the axis is
   the one of the interpolated angles. The number of steps bounds the chord
   error of the far end of the tool assembly (`L t^2 / 8 <= tolerance`, so the
   angle step is at most `sqrt(8 tolerance / L)`) and the step of the tip.
4. **Checks** (`multiaxis/check.rs`, `shapes.rs`). At each pose:

   | Finding | Test | Severity |
   |---|---|---|
   | `gouge` (`CLCHECK-MA-GOUGE`) | flutes inside the part mesh by more than `gouge` | will fail |
   | `holder_part` (`CLCHECK-MA-HOLDER-PART`) | shank, holder or spindle body closer than `clearance` to the part | unsafe |
   | `holder_stock` (`CLCHECK-MA-HOLDER-STOCK`) | shank, holder or spindle body closer than `clearance` to the uncut stock | costly (the stock is not simulated, so earlier cuts may have cleared it) |
   | `fixture_touch` (`CLCHECK-MA-FIXTURE`) | any piece of the assembly closer than `clearance` to a fixture | unsafe |

   Poses of one block that give the same finding are merged into one, at the
   NC line, with the worst depth and its pose.
5. **Report** (`cl-check` `multiaxis/report.rs`). A brief text form and the
   shared finding form of CamCraftLabs#34.

## Shapes from the CamCraft project

The catalog cases (`multiaxis-catalog`) take their shapes from the project,
never from the case TOML (`multiaxis/project.rs`):

- the **tool and holder** from the named tool entity: `kind`, `diameter`,
  `corner_r`, `flute_len`, `shank_d`, `shank_len`, `holder_d`, `holder_len`.
  `holder_d`/`holder_len` are the physical holder bands CamCraft's verification
  stacks on the flute and the shank; a zero means no holder.
- the **spindle body** from the project machine's `spindle_d` and
  `spindle_len`. It stands on the end of the holder and is checked like the
  holder (not a cutting piece). The tool `reach` stays the end of the holder,
  so the sampling limits do not change when a spindle body is present. When
  the machine states neither, there is no spindle shape; stating only one is
  an error.
- the **stock** is fitted to the part mesh as the case's build states (box or
  cylinder with a margin) and checked against the project's stock entity: the
  fit must reproduce what CamCraft fitted.

The catalog case TOML names the files, the tool entity, the stock fit, the
tolerances and the pose budget; any `[[fixture]]` solids are extra to the
project. The own sample case (`multiaxis --case`) still names its tool in TOML
because it is an invented case with no project; its fields are the same names.

## Catalog cases and triage

`pilot/clcheck/multiaxis/catalog.toml` holds the three CamCraft catalog cases:
`multiaxis/five-axis`, `multiaxis/indexed` and `multiaxis/wrapped`. Each names
the machine, NC program, `.camproj`, part OBJ, tool entity, stock fit,
tolerances and a pose `budget`. `pilot/clcheck/multiaxis/checkout.sh` makes a
read-only copy of the files the tests need from a CamCraft git directory; the
CI lane gets the same files from a sparse checkout.

`pilot/clcheck/multiaxis/triage.toml` records every finding a catalog run may
have. The match is on case, kind, operation, obstacle, piece and, when the
entry states one, `max_depth`; the NC line is not part of the key. A finding
that matches no entry fails the run (untriaged), and an entry that matches no
finding also fails it (stale), so the list stays honest in both directions.
A bug in CamCraft or in the check is filed, not triaged; an entry is a
tolerance record, in our own words.

The current catalog run (release CLI, CamCraft catalog meshes, 0.01 mm gouge
threshold; one run on one machine, the debug-profile integration tests measure
1.05 s, 0.24 s and 1.17 s on the same meshes):

| Case | Moves | Poses | Time | Findings | Triage |
|---|---:|---:|---:|---:|---|
| `multiaxis/five-axis` | 3 511 | 18 729 | 0.12 s | 42 | 24 Swarf wall, 9 Contour surface, 9 Flow surface; worst 0.074 mm |
| `multiaxis/indexed` | 3 596 | 9 960 | 0.01 s | 0 | none |
| `multiaxis/wrapped` | 10 571 | 17 943 | 0.12 s | 267 | Wrap finish; worst 0.049 mm |

The five-axis project states a 0.1 mm tolerance for each of its three
strategies and the wrapped project states 0.2 mm for `rotary_parallel`; the
check runs at 0.01 mm, so it also reports shallow end-face grazes inside the
tolerance the project itself states. Those are recorded in `triage.toml` with
`max_depth` set to the strategy's own tolerance: a deeper finding stays
untriaged. The wrapped findings were checked by distance from the reported tip
to the part mesh: they are real shallow grazes of a 3 mm ball, not a geometry
error.

## Table-table sign proof

The wrapped case is a posted table-table program: the work turns about the A
axis and the program words are machine positions (`rtcp = false`, stated in
the case because the machine file is silent). The test
`the_table_table_sign_is_proved_against_the_posted_program` reads the CL moves
from the project's operation caches and matches every CL feed move, in order,
against the posted feed waypoints: the kinematic pose of the NC waypoint must
be within 0.005 mm of the CL point and within 0.001 of the CL axis (about
0.06 degrees). The same waypoints with `rtcp = true` must fail to match, so
the test proves the frame and the sign, not just a number of matches. Some
matched poses have `|A|` over 30 degrees (the groove operation turns through
many turns).

## Seeded faults in a catalog case

`crates/cl-check/tests/multiaxis_seeded.rs` seeds the three faults, and a
spindle-body touch, into the five-axis catalog case and requires the finding
at the NC line that holds it.
The clean catalog program runs with the same case at a 0.5 mm gouge threshold
and has no finding (the catalog's own grazes reach 0.074 mm), so each finding
below comes from its seed.

| Fault | The seed | Finding |
|---|---|---|
| Tilted gouge | an appended feed to a swarf pose with the B sign wrong (`B-75.` where the program cuts at `B75.`) | `gouge`, flutes against the part, at the seeded line |
| Holder touch | a horizontal feed at Z-100 under the part: the flutes and shank stay clear, the holder does not | `holder_part` at the seeded line |
| Fixture touch | a horizontal feed at Z-100 into a clamp box below the part | `fixture_touch`, flutes against the clamp, at the seeded line |
| Spindle touch | a horizontal feed at Z-150 under the part: the flutes, shank and holder stay below the part, the project's 90 mm by 110 mm spindle body (on top of the holder) runs through it | `holder_part`, piece `spindle` and no other piece, at the seeded line |

The spindle seed fails when the catalog run stops adding the project's
spindle body, so it pins the spindle wiring of `catalog::run_with`, not only
`Assembly::with_spindle`. With `CAMCRAFT_CHECKOUT` set, a missing or bad
`catalog.toml` or `triage.toml` fails the catalog tests; they skip only when
no checkout is set.

The sample case in `crates/camcraft-clcheck/cases/` keeps the original three
seeded-fault tests (`multiaxis/check_tests.rs`) as well.

## Conventions and assumptions

- **Sign and order.** The sign is CamCraft's `tool_rh` default: a plus angle
  turns the tool right-handed about the rotary `axis` relative to the part.
  The tool axis is `(table rotaries, nearest the tool first) (head rotaries,
  nearest the base first) Z`: for A over B on the head it is `Rx(A) Ry(B) Z`,
  which the indexed catalog case confirms (A33.69 B25.659 gives the CL axis
  (0.433, -0.5, 0.75), CamCraftLabs#22). The table-side order is proved against
  the posted wrapped program by the test above.
- **Program frame.** With tool centre point control (`controller.rtcp true`,
  or a leaning head-side axis when the key is absent, as CamCraft infers it)
  X, Y, Z are part-frame tip positions. Without it, only table-side rotaries
  are supported: the work turns about the rotary `pivot` (a child without
  `pivot` takes its parent's plus its `offset`), and the part-frame tip is the
  program point turned back. A work-turning rotary with no `rtcp` statement is
  refused, because the frame depends on the control. A head-side rotary
  without `rtcp` is refused.
- **Rotary words.** Each rotary turns linearly in its program value between
  two waypoints, so C350 to C10 goes the long way round. That is the
  linear-axis mode of most controls; a control in a shortest-path rotary mode
  would differ.
- **Frame codes.** G68, G68.2, G51, G51.1, G52, G92, G92.2 and G92.3 change
  how X Y Z are read; the reader refuses them by name. G69, G50, G50.1 and
  G92.1 (cancels) are accepted. G49 and plain G43 end tool centre point
  control; G43.4 and G43.5 start it (assumed on at the start). On a machine
  with `rtcp`, a move that names X, Y or Z while control is off is refused. A
  rotary-only move while it is off reads but yields no waypoint, and the start
  of the first move after `G43.4` is unknown.
- **Rapids.** The path of a rapid between two poses is assumed straight in the
  tip and linear in the angles; a finding on a rapid says so. A move with an
  unknown start (the first one, or after G28/G53) is checked at its end pose
  only.
- **Arcs, canned cycles, G93.** G2/G3 and canned cycles are refused by name.
  G93/G94 words are read but the sampling is geometric, not by inverse time.
- **Bull-nose.** The corner is a core cylinder (radius `diameter/2 - corner_r`)
  below the corner height and the full body above it; the sliver between them
  is not modelled.
- **Depth.** The depth of a gouge is the larger of the parry contact depth
  and, for probe points on the flute axis that are inside the closed part
  mesh, their distance to the surface (the radius is not added: a tip touching
  a floor must read about zero). The contact depth alone stops growing when
  the axis crosses the surface and misses a tool wholly inside the part. The
  depth is an estimate for ranking, not an exact penetration; a finding exists
  when it is above `gouge`.
- **Precision.** parry3d works in `f32`; the poses are computed in `f64` and
  rounded when they enter parry. Keep `gouge` and `clearance` at 0.005 mm or
  more.

## Run time and a bounded check

`[tolerance] budget` (default 2 000 000 poses; the catalog cases state 400 000)
bounds a run: when the program needs more poses, the chord tolerance and the
tip step are grown together (factor 1.25 for each try) until it fits, and the
report prints the factor. A budget that cannot be met is an error. The coarse
run keeps the larger faults and can miss a sliver; a report with a factor above
1 is a bounded check, not a proof.

The bounded pre-merge lane is
The `multiaxis` job of `.github/workflows/nightly.yml`: nightly against CamCraft
`main`, on `workflow_dispatch` with a `camcraft_ref` input, and on pull
requests that touch the check. It builds `cl-check` in release, runs the
catalog cases through `multiaxis-catalog` with the triage file, and runs the
seeded-fault and table-table tests against a sparse read-only checkout of
CamCraft. This workflow adds a `schedule` and a `pull_request` trigger that
the owner has not yet approved. The Notes of
[CamCraftLabs#95](https://github.com/mkinney/CamCraftLabs/issues/95) state
that this lane needs the maintainer's approval for a new Actions trigger (our
reading: both of these triggers); that approval is not yet recorded on the
issue.

## Not done

- Head-side machines without tool centre point control are refused by name.
- Arcs (G2/G3), especially with a tilted axis, and canned cycles are refused
  by name; G93 inverse time is read but not modelled (sampling is geometric).
- The head-table axis order is derived from the machine tree but is not yet
  checked against a posted program.
- The stock is not simulated: a `holder_stock` finding may have been cleared
  by earlier cuts.
