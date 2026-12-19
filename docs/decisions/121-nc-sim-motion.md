---
issue: 121
summary: "nc-sim motion model and cycle time (CamCraftLabs#175): trapezoid speed profile per move, corners by the path mode the facts describe (G61/G61.1 stop, G64 blends within P in inch, bare G64 takes the facts' default, no mode yet = not simulated), dwells in seconds only by a fact; every model value in the machine file's `[motion]` table with basis (manual with page, or calibration) and source; a missing value means \"not simulated\" by name; the 770MX has calibration rapid rates from CamCraft's file and no accelerations yet, so it gets \"not simulated\" plus a lower bound; `--format json` gives `path`, `cycle_time` and an `NS-CYCLE-TIME` note"
---

## CamCraftLabs#121 - nc-sim step 3 (CamCraftLabs#175): motion model and cycle time

**Decided.** nc-sim estimates a cycle time for each accepted program, from the path it
already builds. `nc-sim <program> --format json` reports the path (every move with its
start, end, feed, arc and seconds) and a `cycle_time` object, and adds one `NS-CYCLE-TIME`
finding (severity `note`) in the shared form of CamCraftLabs#34. The estimate is the
estimate, or "not simulated" with every missing value named. A lower bound is reported in
both cases.

**Why.** The issue asks for a trajectory model with the documented accelerations and the
blending mode, and a cycle time. It also says that a value the manual does not give is a
calibration value with its source, and that a missing value gives "not simulated", never a
guess.

### The model

- **Speed along a move.** A trapezoid profile: speed up with the path acceleration, cruise,
  slow down. The path acceleration of a line is the smallest `accel[axis] / share[axis]`
  over the axes that move (the share is the axis component of the unit direction). An arc
  takes the smallest acceleration of its plane axes, and of the normal axis by its share
  on a helix.
- **Top speed.** Feed moves run at F, capped at the machine's maximum feed. G93 moves run
  in their given time, 60/F seconds. Rapids run at the smallest `rapid[axis] / share[axis]`.
  Arcs also run at most at √(acceleration × radius), because the acceleration towards the
  centre is v²/r.
- **Corners.** Each junction gets a top speed, and a backward and a forward pass keep every
  move within reach of its neighbours (v² = v0² + 2·a·s). The path mode in force for the
  move that ends at the corner decides:
  - **G61 and G61.1 stop** unless the next move goes on in a straight line. The facts are
    "exact stop mode, halts at every programmed endpoint ... unless consecutive moves are
    exactly collinear" (Tormach Knowledge Base: PathPilot Post Processor Guidelines, p.4)
    and "exact path control mode" (Tormach Knowledge Base: Programming - 1100MX, p.13).
    An exact path cannot turn a corner at speed, so both stop at a corner.
  - **Straight on.** Two moves are collinear when the turn between them is below 1e-9 rad.
    The turn is atan2(|a × b|, a · b) of the two unit directions, whose rounding is about
    1e-16 rad; acos(a · b) is not used, because one ulp below 1 already gives about
    1.5e-8 rad. A straight junction keeps its speed in every path mode, and needs no mode.
  - **G64 P rounds the corner** by at most P, with a circular blend tangent to both moves.
    Its radius is r = P·sin(h)/(1 − sin(h)), where h is half the inside angle. The blend
    must fit in half the shorter move. The speed through it is √(a·r). The facts used:
    G64 is path blending, and a bare G64 takes P0.005 (Tormach Knowledge Base: G64/M59
    Guide, p.1); G64 P is always in inch, even in G21 (same page).
  - **No path mode yet.** Before the program sets G61, G61.1 or G64, a corner is "not
    simulated": no fact gives the mode at power-up. CamCraft's Tormach posts set
    `G64 P0.001` on line 3, before any move.
- **Time between moves.** A dwell counts in seconds only where a fact gives that unit:
  G4 (Tormach Knowledge Base: Programming - 1100MX, p.8), and the bottom dwell of G82, G86
  and G89 (same document, p.18 and p.19). A tool change (M6) and a spindle start (M3/M4
  from stopped or in the other direction; also the G86 restart) take the machine file's
  times. Every such event stops the motion. M0/M1 are counted, not timed: the operator's
  time is not part of the cycle time.
- **Not simulated:** probing (the time until contact is not known), moves of a rotary axis
  (no rotary rates), G84 (spindle reversal time), a dwell with no unit fact, a negative P
  on G82/G86/G89 (G4 with a negative P is refused by its alarm fact; no fact covers the
  cycles, so they are not refused, only not timed), G64 P0, and a corner without a path
  mode. Each gives its reason, and the estimate is `null`.

### Values: a basis and a source for each one

The machine file has a `[motion]` table: `rapid.x/y/z`, `accel.x/y/z`, `tool_change_s`
and `spindle_start_s`. Each value has `value`, `basis` (`manual` or `calibration`),
`source`, and `page` (required for `manual`). The loader refuses a value without a source,
a manual value without a page, and a rate or acceleration of zero or less. A value that is
missing is not filled in: the estimate is "not simulated" and names the missing value.
`cycle_time.parameters` lists every value and fact that the estimate used, with its basis.
Facts are listed with their document, page and ncfact id. Machine-file values are listed
as `calibration` or `manual`, as the file says. The feed limits are listed with the
basis, page and source of their `[sources]` entry
([121-nc-sim-value-sources.md](121-nc-sim-value-sources.md)).

**Tormach 770MX.** The PathPilot facts give no axis rate or acceleration. The rapid rates
(X 300, Y 300, Z 250 in/min) are `calibration` values from CamCraft's own
`tormach-770mx.mch`, with that source. No source gives the accelerations, the tool change
time or the spindle start time, so they are left out. The 770MX estimate is therefore "not
simulated" with those values named, plus the lower bound. The owner's timed runs
(CamCraftLabs#173) give the values, and CamCraftLabs#178 compares the estimate with the
runs within a stated tolerance.

### Lower bound and assumed positions

`lower_bound_seconds` is the time at the programmed feeds and rapid rates with no
acceleration, plus the known dwells. No run can be faster at 100 % override. It needs the
rapid rates only, so the 770MX gets it today. `assumed_position_seconds` is the part of the
estimate spent on moves that start or end at an assumed position: the first move from the
program start, and G28/G30 moves to stored positions, which the simulator takes as zero.

**Dropped.**
- Accelerations from LinuxCNC defaults, other machines or memory: no citable source, and
  the issue forbids a guess.
- Timing from `rs274`: it gives no times.
- Reporting only the lower bound: the issue asks for a trajectory model.
- Jerk limits and Tormach's M59 smoothing: no fact gives the numbers, and M59 is "not
  modelled" by the interpreter, so a program that uses it is not simulated.
- G64 Q (segment merging) and R (PathPilot 2.11): they change the path, not the corner
  speed, and the model blends single corners.
- The path shortened by a blend: at most a few times P per corner.
- Per-axis speed limits on feed moves, beyond the maximum feed: the machine file had none
  then. It has them now, and the model uses them
  ([121-nc-sim-machine-frame.md](121-nc-sim-machine-frame.md)).
- A spindle speed change while the spindle turns: no time value. The timed runs show
  whether it matters.

**Cost to change.** A calibrated value is a `[motion]` entry in the machine file. Its
`source` names the run record or the manual page. No code change is needed; the tests on
the 770MX file then need their expectation of "not simulated" changed. A new path mode or
dwell unit is a fact in ncfacts; `MotionFacts` reads it with no code change, as long as it
uses the same predicates (`is_a` with "exact" or "blend", `unit_of`, a note with "default"
and a P value). The JSON fields (`path`, `cycle_time`) are new. Renaming them breaks
callers of `--format json`. The findings schema is unchanged (`NS-CYCLE-TIME` is a normal
`note`).
