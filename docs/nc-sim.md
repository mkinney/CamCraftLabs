# nc-sim: a data-driven control simulator (step 1)

`nc-sim` reads an NC program the way a control does, and says whether the control accepts
it, what path it moves, and which machine limits it touches. One engine; each control is
data: its rules come from [ncfacts](ncfacts.md) (each with document and page) and the
machine from a small machine file. First machine: Tormach 770MX with PathPilot
(CamCraftLabs#46, step 1: interpreter and limits, comparison with `rs274`, seeded faults).

**Status:** step 1 of CamCraftLabs#46 is done. Step 2 (the test program set, the run
record format and the owner's real-machine runs) is tracked in CamCraftLabs#99. Step 3,
the motion model and cycle time (CamCraftLabs#175), is done; see "Motion and cycle time"
below. Step 5, a second control from data only (CamCraftLabs#177), is done; see "A second
control" below. The collision check (CamCraftLabs#176) is in the engine. It can place solids
that move with the spindle, as on the 770MX, whose table carries X and Y. The 770MX
machine file has its table, placed from Tormach's documents. With the job's work offset and
tool, nc-sim reports a tool that meets it. The column, head and enclosure have no source yet,
so on that machine the check as a whole stays "not simulated". The harness that compares the cycle time with the timed air cuts
(CamCraftLabs#178) is ready and waits for the real records of CamCraftLabs#173.

## Use

```sh
cargo build --release -p nc-sim
target/release/nc-sim program.nc --machine tormach-770mx          # one program
target/release/nc-sim program.nc --machine tormach-770mx --format json   # shared findings (CamCraftLabs#34)
target/release/nc-sim program.nc --machine tormach-770mx --canon program.nc.canon   # compare with rs274
target/release/nc-sim program.nc --machine tormach-770mx \
    --work-offset 7,-3.75,-8 --tool-envelope 0.25,1.5,1.8,2 \
    --start-position 7,-3.75,0                                    # collision check for one job
target/release/nc-sim rules --machine tormach-770mx               # codes the facts refuse or disagree on
target/release/nc-sim program.nc --machine linuxcnc-3axis         # the second control (LinuxCNC)
lane/nc-sim.sh <camcraft-checkout> out/                           # the whole lane (needs Docker)
```

A machine name is looked up as `machines/<name>.toml`; ncfacts are read from `data/ncfacts`.
A program ends as **accepted**, **refused** (the first error, with the manual page) or
**not simulated** (a construct that the facts do not cover; the reason is printed, nothing
is claimed). Exit code: 1 when refused, 2 on a usage error.

## What step 1 simulates

| Part | How |
|---|---|
| Code support | A G or M code is *documented* (facts describe it and none says it is unsupported), *unsupported* (a fact says so for a mill: refused, with page), in *conflict* (facts disagree: not simulated) or *unknown* (no fact: not simulated). Qualified facts (`lathe`) are not read for a mill. |
| Modal state | units G20/G21, plane G17/G18/G19, distance G90/G91, arc distance G90.1/G91.1, feed mode G93/G94, compensation G40/G41/G42, tool length G43/G49, work offset G54 to G59.3 and G54.1, path mode, retract G98/G99, tool, spindle, coolant. Printed at the end of each run. |
| Rules from facts | modal group conflicts, required words (`G4 P`, `G73 Q R`, `G53` axis), alarm texts (no F word, empty G0, negative dwell, zero Q, `G41` D, `G43` H, G86 with the spindle stopped, arc plane words), block limits (256 characters, 4 M words), tool numbers 0 to 1000, `G54.1` P 1 to 500, program length. Each refusal cites the fact. |
| Motion | G0, G1, G2/G3 (centre and radius format, any plane), G28/G30 as two traverses, G53, G38.x (checks only), canned cycles G73, G81 to G86 and G89 (XY plane, absolute). The path is a list of lines and arcs in program units. |
| Machine limits | travel (by the span of the program, because the work offsets are not known), spindle minimum and maximum, feed maximum along the path and, where the machine file gives `[feed] x`, `y`, `z`, of each axis (a straight move splits F by direction; on an arc the axes of the plane count as the whole F, the normal axis of a helix by its arc length), tool changer pockets, a feed move with no tool loaded (an own rule, marked as such). They are findings, not refusals. Each one names the source of the limit from the machine file's `[sources]`, with the page when it is a manual value. |

Every issue converts to the shared finding form (`findings` crate): what, why with source,
measured value and limit, suggestion or the reason for none.

## What it does not simulate (yet)

Macro programs (`O` words, `#` parameters, expressions: the probing programs), `G10 L2/L20`
and `G92` (they move the work offsets), rigid tapping, `G37`, G41.1/G42.1, cycles in other
planes or in incremental mode, cycles that rely on sticky `Z`/`R`, a G73/G83 without `Q`
where the facts do not require it (no peck depth), and the radius check of an
arc end point. These are reported as "not simulated" with the line and the
reason.

## Motion and cycle time (CamCraftLabs#175)

A single program has one of these exit statuses:

| Status | Meaning |
|---|---|
| 0 | accepted, and nothing that the program alone decides is left out |
| 1 | the control refuses it, it needs more travel than the machine has, or it has a collision |
| 2 | usage or input error |
| 3 | no failure, but not simulated to its end, or a part is listed as `NOT CHECKED` |

`NOT CHECKED` is said for a program that moves before `G20` or `G21` (no fact gives the units at
program start, so cycle time and collision are not compared, and feed and travel only with the limit
that is the larger number of the two units: what is over it is a finding in inch and in mm), for one
with no move,
and for line ends of CR alone. The cycle time and the collision check name the machine and job
values that they lack; that does not change the status. The lane exits 3 in the same way.
The travel counts how far an arc reaches, not only its end point.

`--format json` adds `path` (every move: line, kind, units, start, end, feed, arc centre,
direction and plane, and its seconds) and `cycle_time`, and the findings get one
`NS-CYCLE-TIME` note in the shared form (the estimate, or "not simulated" with the reason).
The brief output prints the same as one `cycle time:` line. The model and its limits are
in [decisions/121-nc-sim-motion.md](decisions/121-nc-sim-motion.md); in short:

- Each move runs a trapezoid speed profile: it accelerates, cruises at its speed and
  slows down, with the acceleration of the machine file. Feed moves run at F (capped at the
  maximum feed, and at the `[feed] x`, `y`, `z` limit of each axis that moves), G93 moves in their given time, rapids at the slowest axis' rapid rate, and
  arcs also at most at √(acceleration × radius).
- Corners follow the path mode that the facts describe: `G61`/`G61.1` stop unless the next
  move goes straight on; `G64 P` rounds the corner by at most P (inch, by the fact; a bare
  `G64` takes the default the facts give). Before the program sets a mode, a corner is
  "not simulated" (no fact gives the mode at power-up).
- Dwells (`G4`, and the bottom dwell of G82/G86/G89) count in seconds where a fact gives
  that unit; tool changes and spindle starts take the machine file's times; M0/M1 are
  counted, not timed.
- Every value of the model is in the machine file's `[motion]` table with a `basis`
  (`manual` with a page, or `calibration`) and a `source`. A value that is missing makes the
  cycle time "not simulated", with the name of the value. `cycle_time.parameters` lists every
  value and fact that the estimate used. The feed limits are there with the basis and page of
  their `[sources]` entry; an entry that is only a text counts as `calibration`
  ([decisions/121-nc-sim-value-sources.md](decisions/121-nc-sim-value-sources.md)).
- `lower_bound_seconds` is the time at the programmed feeds and rapid rates with no
  acceleration, plus the known dwells: no run can be faster. It is given even when the
  estimate is not simulated.
- `assumed_position_seconds` is the part of the time spent on moves that start or end at an
  assumed position (the program start and the stored G28/G30 positions are taken as zero).

**Tormach 770MX today:** the rapid rates are calibration values from CamCraft's own machine
file. No source gives the axis accelerations, the tool change time or the spindle start
time, so the 770MX cycle time is "not simulated" with those three named, plus the lower
bound. The owner's timed runs (CamCraftLabs#173) give them; CamCraftLabs#178 compares the
estimate with the runs.

## A second control (CamCraftLabs#177)

LinuxCNC on a generic 3-axis mill runs from two data files only:
`data/ncfacts/linuxcnc.jsonl` (LinuxCNC Documentation 2.9.7, each fact with its page) and
`machines/linuxcnc-3axis.toml`. No engine code was added for it.
`crates/nc-sim/tests/second_control.rs` shows that:

- the two files, copied alone into an empty folder, are enough to run a program;
- no engine source names a control or a machine;
- the same program follows each control's facts. `G54.1` is accepted on PathPilot and
  "not simulated" on LinuxCNC (no fact). A LinuxCNC refusal cites the LinuxCNC page.

A missing fact gives "not simulated", never a guess. This holds for a code no fact
mentions, for a code whose facts are taken out of the file, and for the motion values
that the machine file lacks. The machine is CamCraft's generic `linuxcnc-3axis.mch`, not
a physical machine. Its values are CamCraft's numbers with that source. The G73/G83 gap
(0.254 mm) and the pocket count (1000) come from LinuxCNC facts. The choice and the
sources are in [decisions/121-nc-sim-second-control.md](decisions/121-nc-sim-second-control.md).

## Machine geometry and collision (CamCraftLabs#176)

A machine file can give `[geometry.table]`, `[geometry.column]`, `[geometry.head]` and
`[geometry.enclosure]` as axis-aligned boxes, and `[collision]` as one tool and holder
envelope. Every solid and the envelope has a `source` and `basis`; a manual value also
has a `page`. The loader refuses a missing source, a manual value with no page, an
inverted box and a non-positive tool size.

For an accepted run, `nc-sim` samples the path in the machine file's units and checks the
vertical tool and holder cylinders against those boxes. A hit is one `NS-COLLISION`
finding, severity `unsafe`, in the shared form, with the geometry and tool sources, the Z
overlap and a suggestion. `--format json` adds a `collision` object; the brief output
prints one collision line. A missing solid or tool envelope, a rotary move, a move with
cutter compensation or a move too long for the sample cap makes the check "not simulated"
with the reason. Compensation (G41/G42) holds the tool beside the programmed path, and after
G40 it stays there until a block gives the axes again. nc-sim does not model that offset (no
fact gives the value behind D), so it names these moves in both frames (see below). It still
checks the programmed path: a hit there is reported, but the offset tool may be clear of it,
and the offset tool may hit where no hit is reported. The solids that the
file does have are still checked, and a hit is reported in either case: read
`collision.checked_against` for what the path was run against.

The seeded tool-into-table and holder-into-column cases, the clear path and the clear arc
are in `crates/nc-sim/tests/collision.rs`, on the test machine
`crates/nc-sim/tests/data/collision-test-mill.toml`. The decision is
[decisions/121-nc-sim-collision.md](decisions/121-nc-sim-collision.md).

**What a solid moves with.** Each solid may set `moves_with`:

- `table` (the default): fixed in the frame of the geometry (see below).
- `spindle`: fixed to the spindle in X, Y and Z, measured from the spindle axis and the
  spindle nose. The nose is the top of the `[collision]` envelope.
- `spindle_xy`: fixed to the spindle in X and Y, measured from the spindle axis. Z is in
  the frame of the geometry.

On a bed mill whose table carries X and Y, such as the 770MX (manual p. 106), the head is
`spindle`, and the column and enclosure are `spindle_xy`. The check places them at each
sample and reports when they meet a `table` solid, for example "the head meets the
table". The loader refuses a spindle-carried solid that would always overlap the tool
envelope. The seeded head, column and enclosure hits and a clear path are in
`crates/nc-sim/tests/collision_carriers.rs`, on
`crates/nc-sim/tests/data/carrier-test-mill.toml`. The decision is
[decisions/121-nc-sim-collision-carriers.md](decisions/121-nc-sim-collision-carriers.md).

**Machine coordinates and the job.** `[geometry] frame` says what the positions are measured
from: `"program"` (the default: the program's coordinates with every work offset zero) or
`"machine"` (the X, Y and Z of G53, with Z at the spindle nose). A `"machine"` file needs the
values of the job:

- `--work-offset X,Y,Z`: the machine position of the program's zero. This is the work offset
  on the control's screen when tool lengths are measured from the spindle nose. The X, Y and Z
  are in the machine file's units, also for a metric program.
- `--tool-envelope DIAMETER,LENGTH[,HOLDER_DIAMETER,HOLDER_LENGTH]`: the tool and holder, also
  in the machine file's units. It is used in place of the file's `[collision]`, if any.
- `--start-position X,Y,Z`: the machine position of the spindle when the program starts, also
  in the machine file's units. Without it the first move is not placed.

G53 moves and moves without G43 are placed by the nose. These are not placed, and are named as
"not simulated": the way from the program start without `--start-position`, the way from
G28/G30, a tool change or a probing move to the next point, the motion of M6 itself, a second
work offset, a second tool (also one that is used before the only tool change) when there
is one `--tool-envelope`, and a canned cycle that starts before X, Y and Z are in its work
coordinates. A program with no move is "not simulated" too.

**When the result can be "checked: no collision".** On a `"machine"` file all of these are
necessary: the four solids, the three values above, and a program with none of the items in the
list, no cutter compensation (G41/G42), no rotary move and no move too long for the sample cap. So a program with an M6 never gets this result, also on a fully measured machine; it can
only report hits, or "no hit found" for the part that was checked. The tests are in
`crates/nc-sim/tests/collision_clear.rs`.

The check trusts the values that it gets: a wrong work offset gives a wrong answer. The tests
are in `crates/nc-sim/tests/collision_setup.rs`; the decision is
[decisions/121-nc-sim-machine-frame.md](decisions/121-nc-sim-machine-frame.md).

**Tormach 770MX today:** the file has the table only, in machine coordinates, derived from
Tormach's documents and not measured. The lane has no work offset, so there the check is
"not simulated". The sizes the manuals give, and what the owner must measure, are in
[nc-sim-770mx-manual-values.md](nc-sim-770mx-manual-values.md), "Geometry for the collision
check".

## Cycle time against the owner's runs (CamCraftLabs#178)

`crates/nc-sim/tests/cycle_runs.rs` compares each real air-cut record in
`data/machine-runs/tormach-770mx/` with the nc-sim estimate at **±10% relative**. A
missing estimate or a run outside the band fails; a run the simulator does not accept is
left to the run-record comparison. The folder holds only the two `sample = true` format
examples, so the harness currently compares nothing and says so. The owner's real runs
are CamCraftLabs#173.

To see the result for each record, run from the repository root:

```sh
cargo run -p nc-sim -- runs --machine tormach-770mx [--report runs.md]
```

It prints a table (record, program, recorded time, estimate, within or fails, with the
reason and the missing values) and exits 1 when a record is outside the band or has no
estimate. On the 770MX today every real record would fail with "no cycle time": the
accelerations, tool change and spindle start times are still missing, and the same runs
are their calibration source. The tolerance and its reason are in
[decisions/121-nc-sim-cycle-runs.md](decisions/121-nc-sim-cycle-runs.md).

The estimate is for 100 percent feed and maxvel override. A record states both sliders of
the timed run (`feed_override_percent`, `maxvel_override_percent`); a time at another
value, or with one not stated, fails, whatever the note says, and cannot calibrate a
`[motion]` value ([decisions/173-run-overrides.md](decisions/173-run-overrides.md)).

A run outside the band passes in one of two ways (`tests/cycle_explained.rs`):

- **Explain it** in the record: `cycle_time_difference = "<why, with the cited cause>"`.
  The row reads "explained". The note never excuses a missing estimate, and a note on a
  run that is inside the band fails as stale.
- **Calibrate from it**: change the `[motion]` value with `basis = "calibration"` and the
  record path in `source`, for example
  `source = "fitted to the X move of data/machine-runs/tormach-770mx/<file>.toml"`.
  Each record path in a motion source must exist, be a real run (not a sample) and have
  a cycle time; the report lists each value and its run.

## Settling the runs against the simulator (CamCraftLabs#174)

`nc-sim settle` compares every record in `data/machine-runs/<machine>/` with nc-sim and
says, record by record, whether it **agrees**, is **explained** in the record, or is
**open**; then it lists the programs of `lane/nc-sim-machine/` that have no real
(`sample = false`) record yet:

```sh
cargo run -p nc-sim -- settle --machine tormach-770mx [--report settle.md]
```

- Accepted or refused: the machine's result against nc-sim's.
- Each measurement with `checks = "cycles.peck_clearance"` (the G73 peck gap of program
  08, the G83 re-entry gap of program 09) against that value of the machine file, by
  `RunRecord::measurement_differences`. A gap off by more than the instrument's
  `resolution` is a difference (one step off, either way, agrees).
- Each DRO reading with `checks = "path.x_max"`, `"path.y_max"` or `"path.z_max"`
  (programs 02, 03 and 04) against the largest X, Y or Z of the simulated path, in the same
  way.
- An accepted run of 02 to 04, 08 or 09 without its `checks` measurement is open. A run that
  the machine refused has nothing to measure. Measurements with no `checks` (the pockets of
  10 and 11) are not compared: nc-sim does not model the cut part.
- A difference is settled in one of two ways: fix nc-sim or the machine file so it goes
  away, or explain it in the record's `difference`. In a real record, the explanation
  must name the document and its printed page (`p. N`); the record reader refuses one that
  does not. Each measurement needs the instrument's `resolution` (CamCraftLabs#173 step 7).

It exits 0 only when every program has a real record and every real record agrees or is
explained. `cargo test -p nc-sim --test run_records` fails on any open record on file.
Today the folder holds only the two sample records, so `settle` lists all eleven programs
and exits 1. The tests are in `crates/nc-sim/tests/settle.rs`; the decision is
[decisions/174-settle-runs.md](decisions/174-settle-runs.md) and
[decisions/174-travel-readings.md](decisions/174-travel-readings.md).

## Assumptions (printed with every run)

- The work offsets are zero and the stored G28/G30 positions are zero. This is also what
  `rs274` assumes with its default parameters, so the path compares directly; on the
  machine the operator's values decide.
- Travel limits are checked as a span (the extent of the program in an axis against the
  length of travel), not as positions.
- The 770MX travel is the operator-manual travel (14 x 7.5 x 13.25 in, the same in the MF
  and ML manuals).
- `--format` takes `brief` or `json`; the JSON has `outcome`, `not_simulated` (line and
  reason), `moves` (count), `path`, `cycle_time`, `collision`, `final_modal` and `findings`. A caller must
  read `outcome` and `not_simulated`: the findings of an accepted program always hold the
  `NS-CYCLE-TIME` note, so a list without problems is not empty.
- An arc in radius format whose R is shorter than half the chord is "not simulated"
  (the facts do not say what the control does).
- An F word in a block that changes units (`G20`/`G21`) is "not simulated" (no fact says
  which units it is in; not checked against `rs274`).
- The 770MX machine values come from the operator manuals, each with its page in the
  file's `[sources]` ([nc-sim-770mx-manual-values.md](nc-sim-770mx-manual-values.md),
  CamCraftLabs#173). The shop's machine's serial starts with **MF** (owner, 2026-12-11,
  CamCraftLabs#173), so the file is the MF column of UM10587 0626A and names it in
  `serial_prefix`: spindle minimum 175 rpm, feed X/Y 300 and Z 250 in/min. The tests hold
  the file to the column of the prefix the real run records name
  ([decisions/99-770mx-machine-values.md](decisions/99-770mx-machine-values.md),
  [decisions/174-mf-serial-prefix.md](decisions/174-mf-serial-prefix.md)).
- The pocket count (10) is from the ATC owner's guide TD10627, not the operator manual;
  the owner accepts that source (CamCraftLabs#173, 2026-12-11).
- The G73 rise between pecks (0.010 inch) is in the MF manual (p. 223); the G83 gap is
  not in the manual, and 0.010 inch is what `rs274` 2.9.4 does. Run sheet program 09
  measures it.
- The rapid rates are CamCraft's own numbers (`basis = "calibration"`); no manual gives
  them.
- The cycle time holds an arc to the feed limit of the axes of its plane along its whole
  length, though each axis is at full speed only for a moment; the lower bound leaves
  that limit out.

## The lane (CI)

`lane/nc-sim.sh` (and the `nc_sim` job of `.github/workflows/nightly.yml`, nightly and on PRs) takes a
NeoTech/Camcraft checkout (read-only), selects the 770MX programs with
`lane/nc-sim-lane.toml` (the tormach goldens, `inch/tormach`, `synth_tormach`, and the
catalog's `multiaxis/wrapped`), and:

1. simulates each program, and for each accepted program estimates its cycle time and runs
   the collision check, both as the single-program CLI does;
2. runs each program through LinuxCNC `rs274` (GPL, only as a separate program in a
   throwaway Debian container: `lane/nc-sim-rs274.sh`), and compares the simulator's path
   (kind, end point, feed, arc centre and direction) with the reader's canonical moves;
3. applies the seeded faults of `lane/nc-sim-faults.toml` to copies of real programs and
   requires that the named rule fires and that it did not fire on the original (a fault may
   name `NS-COLLISION` with `expect = "finding"`);
4. runs the faulty copies through `rs274` too, and compares what the reader does with what
   the fault file says (`reader = "refuse" | "accept"`, with a note where it differs from
   the simulator).

The lane fails when a program is refused (CamCraft posted it), a program has an
`NS-COLLISION` finding, a difference with `rs274` is not explained in
`lane/nc-sim-lane.toml`, a seeded fault is missed, or `rs274` does something the fault file
does not expect.

The report has a `cycle time` and a `collision` column for each program, and the summary
counts the programs with an estimate and with a collision. Each reason for "not simulated"
is written once in the summary, not in every row. On the 770MX both are "not simulated"
until the machine file has its accelerations and whole geometry, and the lane a work offset
and tool for each program, so the lane shows the lower
bound of each cycle time and does not fail for the missing values. The tests are in
`crates/nc-sim/tests/lane_motion.rs`; the decision is
[decisions/121-nc-sim-lane-motion.md](decisions/121-nc-sim-lane-motion.md).

### Result on CamCraft `main` (2026-12-06, LinuxCNC rs274 2.9.4)

41 programs: 33 accepted (all with the same path as rs274), 0
refused, 8 not simulated (7 probing programs with macros, 1 with `M207`). 18 of 18 seeded
faults caught. Differences between the manual facts and stock `rs274`, found by the lane,
for the owner to settle on the machine:

- `G0` with no axis word: the PathPilot fact says alarm; `rs274` accepts.
- `G41 D0`: the PathPilot fact says alarm; `rs274` accepts.
- `G54.1 P501`: `rs274` does not know `G54.1`; the fact gives P1 to P500.

## Remaining (issue steps)

Step 2: the owner's real-machine runs (accept/refuse, cycle time), to settle the
differences above. The serial prefix is answered (MF, owner 2026-12-11, CamCraftLabs#173)
and the machine file takes the MF column. The programs are in
`lane/nc-sim-machine/` (eleven programs, `expected.toml` with the simulator result of each,
and `RUN-SHEET.md` with the order and a blank record for each). A run is recorded in
`data/machine-runs/tormach-770mx/*.toml`; `crates/nc-sim/src/run_record.rs` reads it and
compares it with the simulator (`cargo test -p nc-sim --test run_records`): accepted or
refused, and each peck gap measurement (`checks = "cycles.peck_clearance"`) against the
machine file and each DRO reading of 02 to 04 (`checks = "path.x_max"` and so on) against
the simulated path, within the instrument's resolution. A record's `serial_prefix` (MF or ML)
must agree with the machine file's own `serial_prefix`, and the tests hold the file to
that manual's spindle minimum and feed limits
([decisions/99-run-record-prefix-and-gap.md](decisions/99-run-record-prefix-and-gap.md),
[decisions/174-mf-serial-prefix.md](decisions/174-mf-serial-prefix.md)).
`nc-sim settle` shows what is still open (CamCraftLabs#174).
CamCraftLabs#121: the owner must measure the 770MX table's place and give its column, head
and enclosure (the checklist is in
[nc-sim-770mx-manual-values.md](nc-sim-770mx-manual-values.md)), and the motion calibration values and real air-cut records that
CamCraftLabs#173 owns. The collision engine and the cycle-time comparison harness are
ready; neither can confirm the real machine until those values and records exist.
