---
issue: 121
summary: "nc-sim second control from data only (CamCraftLabs#177): LinuxCNC from `data/ncfacts/linuxcnc.jsonl` and a new `machines/linuxcnc-3axis.toml` (CamCraft's generic machine, values with their source; G73/G83 gap 0.254 mm and 1000 pockets from LinuxCNC facts), no engine change for it, shown by a two-file run from an empty folder, a test that no engine source names a control or machine, and per-control results; a missing fact means \"not simulated\"; one control-agnostic engine fix in its own commit (G73/G83 without Q looped forever, now \"not simulated\"); Haas classic and FANUC 0i-F dropped"
---

## CamCraftLabs#121 - nc-sim step 5 (CamCraftLabs#177): a second control from data only

**Decided.** The second control is **LinuxCNC** on a generic 3-axis mill. It is two data
files and nothing else:

- `data/ncfacts/linuxcnc.jsonl`: the control's rules (already on main; LinuxCNC
  Documentation 2.9.7, each fact with its PDF page);
- `machines/linuxcnc-3axis.toml`: the machine (new).

`nc-sim <program> --machine linuxcnc-3axis` runs it with the same engine as the Tormach
770MX. The commit that adds the control changes no file under `crates/nc-sim/src`.
`crates/nc-sim/tests/second_control.rs` shows this three ways:

1. **Only its two files.** A test copies the machine file and the one fact file into an
   empty folder, loads them from there and runs a program. The path is the same as with
   the whole fact folder.
2. **The engine names no control.** A test reads every engine source file
   (`crates/nc-sim/src/*.rs`, code only, not comments) and fails if any control in
   `data/ncfacts/` or any machine in `machines/` is named there. A control-specific branch
   in the engine would need such a name.
3. **The facts decide.** The same program gives different results on the two controls
   because their facts differ. `G54.1 P1` is accepted on PathPilot (a fact documents it)
   and is "not simulated" on LinuxCNC (no LinuxCNC fact mentions it). A refusal on
   LinuxCNC cites the LinuxCNC manual: G83 without Q gives `NS-WORD-MISSING`, PDF p.971.

**A missing fact gives "not simulated".** Tests show this for a code that the facts do
not mention (`G54.1`), and for a code whose facts are taken out of a copy of the fact
file (`G81` is accepted with the facts and "not simulated" without them; it is not
refused). They also show it for the motion values that the machine file does not give:
the cycle time is "not simulated", with `motion.accel.x/y/z`, `motion.tool_change_s` and
`motion.spindle_start_s` named, plus the lower bound.

**Why LinuxCNC.** The issue names `data/ncfacts/linuxcnc.jsonl` as its example. Its facts
use the predicates that the engine already reads: `requires_word`, `alarm_if`,
`in_modal_group`, `unit_of` (G4 P in seconds, p.937), and `is_a` for `G61` "exact path"
and `G64` "path blending" (p.955). They also give the two machine values that CamCraft's
machine file lacks:

- the G73 rise and the G83 re-entry gap, 0.010 in = 0.254 mm (p.958 and p.971);
- the tool table's largest pocket number, 1000 (p.896).

The fact file is separate from PathPilot's: different documents and different facts.
That PathPilot is built on LinuxCNC does not make the two fact files the same. For
example, the LinuxCNC facts have no `G54.1` and no G73 `requires_word`.

### The machine file and its sources

The machine is CamCraft's own generic `linuxcnc-3axis.mch` (CamCraft assets), not a
physical machine. No manual gives its values, so each value is CamCraft's number, written
down with that source. The two exceptions above come from the facts. The values follow
the same rule as the 770MX file (`docs/decisions/121-nc-sim-motion.md`):

- **Travel 300 x 300 x 100 mm.** CamCraft gives min/max positions of ±300, ±300 and
  ±100 mm. The smaller reading, max rather than max - min, is taken. On the 770MX,
  CamCraft's ± numbers equal the manual travel (`docs/nc-sim-770mx-manual-values.md`), and
  the smaller length cannot let an overtravel pass. `data/support/machines.toml` reads the
  same CamCraft file as max - min, 600 x 600 x 200 mm. The two readings are left
  different on purpose: the support page shows what CamCraft's file says, while nc-sim
  takes the reading that does not let an overtravel pass.
- **Feed maximum 1500 mm/min.** CamCraft gives X 4000, Y 4000 and Z 1500. The machine file
  has one number, and the lowest one holds for every axis.
- **Spindle 100 to 24000 rpm**, from CamCraft's file.
- **Rapid rates X 5000, Y 5000, Z 2000 mm/min** are `calibration` values, from CamCraft's
  `max_rapid_speed`.
- **No accelerations, tool change time or spindle start time.** There is no source, so
  the cycle time is "not simulated" by name.

### One engine fix in the same pull request

Adding LinuxCNC showed a hang that any control could reach. `G73` or `G83` without `Q`,
on a control whose facts do not make Q a required word, looped forever: the peck depth
fell back to 0, so the next depth never got below the current one. This applies to
LinuxCNC's G73 and to any machine file given with `--machine file.toml`. Such a cycle is
now "not simulated" ("without Q"). The 770MX does not change, because its facts require Q
and it is still refused there. The fix is a separate commit before the data-only commit.
It names no control, and the test of point 2 still passes.

**Dropped.**
- **Haas classic mill.** Its facts are rich, but Haas takes the G73/G83 gap from Setting 22,
  a shop setting with no default in the operator manual (96-8000 Rev Y, p.213 gives only
  its range). G83 also retracts by Setting 52. The machine file would need a gap with no
  source, which is a guess.
- **FANUC 0i-F.** Most of its facts are `parameter_controls`. Few use the predicates that
  the engine reads, so most programs would only be "not simulated".
- **Making `peck_clearance` optional in the machine file.** That is an engine change, and
  the issue asks for none. LinuxCNC's facts give the value.
- **A hash of the engine sources pinned in a test.** It would break on every later engine
  change, also changes unrelated to a control. The name scan and the two-file run test the
  property itself.

**Cost to change.** A third control is again a machine file and, if missing, an ncfacts
file: no code. Calibrated LinuxCNC motion values are `[motion]` entries with their source.
The name-scan test fails if engine code ever names a control or machine. Such a branch
then needs its own decision, or the test's list changes.
