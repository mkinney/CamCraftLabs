---
issue: 121
summary: "nc-sim lane: the cycle time and the collision check run on every program the lane reads, with a column each in the report and each \"not simulated\" reason once in the summary; an `NS-COLLISION` finding fails the lane; a seeded fault may name `NS-COLLISION`; \"not simulated\" does not fail the lane while the 770MX file lacks accelerations and geometry"
---

## CamCraftLabs#121 - nc-sim lane: cycle time and collision for each program

**Decided.** The lane (`nc-sim lane`, `lane/nc-sim.sh`) runs the cycle-time estimate and
the collision check on every program it reads, as the single-program CLI already did.
The report gets a `cycle time` and a `collision` column and two summary lines: how many
accepted programs have an estimate, and how many programs were checked and how many have a
collision. Each reason for "not simulated" is written once in the summary. A program with
an `NS-COLLISION` finding **fails the lane**, as a refused program does. A seeded fault may
name `NS-COLLISION` (`expect = "finding"`): the seed check now sees the collision findings
as well as the simulator's own.

**Why.** Before this change the collision check and the cycle time ran only for one
program at a time. The lane, which reads every 770MX program that CamCraft posts, printed
neither. A posted program that drove the tool into the table passed the lane with exit 0
on a machine file that had geometry. That is a check that can pass a bad program. The
issue asks for a cycle time "for each accepted program" and for a seeded collision to be
reported; the lane is where each program is read.

**Dropped.**
- Failing the lane when the cycle time or the collision check is "not simulated": the 770MX
  machine file has no accelerations and no geometry yet (CamCraftLabs#173), so every run
  would fail for missing data, not for a bad program. The report says "not simulated" with
  the reasons, and the lower bound of each cycle time.
- A cycle-time limit that fails the lane: no issue gives one, and an estimate is a note,
  not a problem (`NS-CYCLE-TIME` is severity `note`).
- Seeded collision faults in `lane/nc-sim-faults.toml` for the 770MX: the 770MX check is
  "not simulated", so such a fault could not be caught yet. The seeded case runs on the
  collision test machine in `crates/nc-sim/tests/lane_motion.rs`. It can move to the fault
  file once the 770MX geometry exists.

**Cost to change.** `Lane::failed` has one `collided()` term; the report cells are two
functions in `lane_report.rs`. Making "not simulated" fail the lane later is one more term
there, once the machine file is complete.
