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
control" below. Collision (CamCraftLabs#176) and the check of the cycle time against timed
runs (CamCraftLabs#178) are tracked in CamCraftLabs#121.

## Use

```sh
cargo build --release -p nc-sim
target/release/nc-sim program.nc --machine tormach-770mx          # one program
target/release/nc-sim program.nc --machine tormach-770mx --format json   # shared findings (CamCraftLabs#34)
target/release/nc-sim program.nc --machine tormach-770mx --canon program.nc.canon   # compare with rs274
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
| Machine limits | travel (by the span of the program, because the work offsets are not known), spindle minimum and maximum, feed maximum, tool changer pockets, a feed move with no tool loaded (an own rule, marked as such). They are findings, not refusals. |

Every issue converts to the shared finding form (`findings` crate): what, why with source,
measured value and limit, suggestion or the reason for none.

## What it does not simulate (yet)

Macro programs (`O` words, `#` parameters, expressions: the probing programs), `G10 L2/L20`
and `G92` (they move the work offsets), rigid tapping, `G37`, G41.1/G42.1, cycles in other
planes or in incremental mode, cycles that rely on sticky `Z`/`R`, a G73/G83 without `Q`
where the facts do not require it (no peck depth), the radius check of an
arc end point, and collision. These are reported as "not simulated" with the line and the
reason.

## Motion and cycle time (CamCraftLabs#175)

`--format json` adds `path` (every move: line, kind, units, start, end, feed, arc centre,
direction and plane, and its seconds) and `cycle_time`, and the findings get one
`NS-CYCLE-TIME` note in the shared form (the estimate, or "not simulated" with the reason).
The brief output prints the same as one `cycle time:` line. The model and its limits are
in [decisions/121-nc-sim-motion.md](decisions/121-nc-sim-motion.md); in short:

- Each move runs a trapezoid speed profile: it accelerates, cruises at its speed and
  slows down, with the acceleration of the machine file. Feed moves run at F (capped at the
  maximum feed), G93 moves in their given time, rapids at the slowest axis' rapid rate, and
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
  value and fact that the estimate used.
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

## Assumptions (printed with every run)

- The work offsets are zero and the stored G28/G30 positions are zero. This is also what
  `rs274` assumes with its default parameters, so the path compares directly; on the
  machine the operator's values decide.
- Travel limits are checked as a span (the extent of the program in an axis against the
  length of travel), not as positions.
- The travel values are probably **twice** the real 770MX travel (CamCraft's min/max read as
  lengths). Until they are confirmed, `NS-TRAVEL` does not catch a real overtravel.
- `--format` takes `brief` or `json`; the JSON has `outcome`, `not_simulated` (line and
  reason), `moves` (count), `path`, `cycle_time`, `final_modal` and `findings`. A caller must
  read `outcome` and `not_simulated`: the findings of an accepted program always hold the
  `NS-CYCLE-TIME` note, so a list without problems is not empty.
- An arc in radius format whose R is shorter than half the chord is "not simulated"
  (the facts do not say what the control does).
- An F word in a block that changes units (`G20`/`G21`) is "not simulated" (no fact says
  which units it is in; not checked against `rs274`).
- The machine file values come from CamCraft's own `tormach-770mx.mch` and are **not yet
  confirmed** against the operator manual or the machine (step 2: the owner's runs).
  The operator-manual values, with pages, are in
  [nc-sim-770mx-manual-values.md](nc-sim-770mx-manual-values.md) (CamCraftLabs#173).
- The G73/G83 clearance between pecks (0.010 inch) is what `rs274` 2.9.4 does; the
  PathPilot facts give no number.

## The lane (CI)

`lane/nc-sim.sh` (and `.github/workflows/nc-sim-lane.yml`, nightly and on PRs) takes a
NeoTech/Camcraft checkout (read-only), selects the 770MX programs with
`lane/nc-sim-lane.toml` (the tormach goldens, `inch/tormach`, `synth_tormach`, and the
catalog's `multiaxis/wrapped`), and:

1. simulates each program;
2. runs each program through LinuxCNC `rs274` (GPL, only as a separate program in a
   throwaway Debian container: `lane/nc-sim-rs274.sh`), and compares the simulator's path
   (kind, end point, feed, arc centre and direction) with the reader's canonical moves;
3. applies the seeded faults of `lane/nc-sim-faults.toml` to copies of real programs and
   requires that the named rule fires and that it did not fire on the original;
4. runs the faulty copies through `rs274` too, and compares what the reader does with what
   the fault file says (`reader = "refuse" | "accept"`, with a note where it differs from
   the simulator).

The lane fails when a program is refused (CamCraft posted it), a difference with `rs274`
is not explained in `lane/nc-sim-lane.toml`, a seeded fault is missed, or `rs274` does
something the fault file does not expect.

### Result on CamCraft `main` (2026-12-06, LinuxCNC rs274 2.9.4)

41 programs: 33 accepted (all with the same path as rs274), 0
refused, 8 not simulated (7 probing programs with macros, 1 with `M207`). 18 of 18 seeded
faults caught. Differences between the manual facts and stock `rs274`, found by the lane,
for the owner to settle on the machine:

- `G0` with no axis word: the PathPilot fact says alarm; `rs274` accepts.
- `G41 D0`: the PathPilot fact says alarm; `rs274` accepts.
- `G54.1 P501`: `rs274` does not know `G54.1`; the fact gives P1 to P500.

## Remaining (issue steps)

Step 2: the owner's real-machine runs (accept/refuse, cycle time), to replace the "not yet
confirmed" values and settle the differences above. The programs are in
`lane/nc-sim-machine/` (eleven programs, `expected.toml` with the simulator result of each,
and `RUN-SHEET.md` with the order and a blank record for each). A run is recorded in
`data/machine-runs/tormach-770mx/*.toml`; `crates/nc-sim/src/run_record.rs` reads it and
compares it with the simulator (`cargo test -p nc-sim --test run_records`).
CamCraftLabs#121: the calibration of the motion values from the timed runs and the check
of the cycle time against them (CamCraftLabs#178), machine geometry and collision
(CamCraftLabs#176).
