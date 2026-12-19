---
issue: 121
summary: "nc-sim cycle time against the owner's timed air cuts (CamCraftLabs#178): a ±10% relative first band, a test over every non-sample air-cut record, and a clear failure when the estimate is missing or outside the band; with only sample records the harness compares nothing and says so, so agreement stays unconfirmed until CamCraftLabs#173 supplies runs; a run outside the band passes only when its record's `cycle_time_difference` explains it or a calibration value cites it as `source` (a cited record must exist, be real and be timed)"
---

## CamCraftLabs#121 - nc-sim cycle time against the owner's timed air cuts (CamCraftLabs#178)

**Decided.** The first tolerance is **±10% relative to the recorded cycle time**.
`crates/nc-sim/tests/cycle_runs.rs` reads every non-sample record in
`data/machine-runs/tormach-770mx/`, keeps the programs that `lane/nc-sim-machine/expected.toml`
marks as air cuts, simulates each one on the 770MX machine file and compares
`cycle_time.seconds` with the record's `cycle_time_s`. A missing estimate, an air-cut
record with no `cycle_time_s`, a run outside the band or a non-positive record fails the
test. A run that the simulator does not accept
is left to the run-record comparison, which owns accepted/refused differences. When the
folder holds no real air-cut record, the test says that it compared nothing; it does not
turn the two `sample = true` format examples into evidence.

**Why.** The motion model uses calibration rapid rates and has no acceleration, tool
change or spindle start values for the 770MX yet (`docs/decisions/121-nc-sim-motion.md`).
±10% is the first band for a control or stopwatch time plus those uncalibrated values;
the owner's runs either support it or force a tighter band and calibration values. The
reason and the band live here so a later change has to state a new reason.

**Dropped.**
- Inventing air-cut records or copying the samples as real runs: CamCraftLabs#173 owns
  the machine runs, and a sample is a format test, not evidence.
- Fitting the motion values automatically from the first records: the issue asks for a
  stated tolerance and an explained run or a cited calibration change, not a silent fit.
- Comparing refused programs: a refused run has no cycle time to compare; the
  run-record test already handles the acceptance difference.
- Treating "no records" as agreement: the test reports that it compared nothing.

**The command.** The same comparison is `nc-sim runs --machine tormach-770mx`
(`crates/nc-sim/src/cycle_runs.rs`), so the owner can check new records without the test
suite. It prints one row for each real air-cut record (recorded time, estimate, result)
and exits 1 when a record is outside the band or has no estimate; with no real record it
says that it compared nothing. The test and the command share one comparison and one
constant (`cycle_runs::TOLERANCE`).

**A run outside the band (CamCraftLabs#178 done-means 3).** Such a run passes only in
one of two ways, and the test and the command check both:
- *Explained.* The record's `cycle_time_difference` says why the time differs, with the
  cited cause (for example a stopwatch that ran on through a prompt, or a fact the model
  does not have, with its source). The row then reads "explained" with the
  difference and the text, and is counted apart from "within". An explanation is
  accepted only for a time outside the band: it never excuses a missing estimate (a
  missing value stays "not simulated"), and an explanation on a run inside the band
  fails as stale, so a note cannot outlive the calibration that fixed it. A
  `cycle_time_difference` without `cycle_time_s` is a record error.
- *Calibrated.* A `[motion]` value changes with the run as its `source`, written as the
  record path (`data/machine-runs/<machine>/<file>.toml`). Every such path in a motion
  source must name an existing record that parses, is not `sample = true` and has a
  recorded cycle time, and the value must be `basis = "calibration"`; otherwise the
  test and the command stop with an error that names the value and the record. The
  cited record must also sit in the runs folder being checked (for the 770MX,
  `data/machine-runs/tormach-770mx/`): a value fitted to another machine's run is not
  "the cited run" of this machine, so it is an error too (CamCraftLabs#178). The
  report lists each value and the run it came from.

**Which records are air cuts (CamCraftLabs#178 done-means 1, "each air-cut record").**
A program is an air cut or a part only because `expected.toml` lists it with `air = true`
or `air = false`. A real record of a program that `expected.toml` does not list is an
error that names the record and the program, in the test and in the command. Before
this, such a record was counted with the part programs and never compared, so a typo in
`program` could keep an air cut out of the comparison. A `sample = true` record is still
skipped first, whatever its program.

The record field `cycle_time_difference` is optional, so every record written to the
earlier format still reads. It is separate from `difference`, which explains an
accepted/refused difference: a timing note must not excuse an acceptance difference or
the other way round.

**Cost to change.** The owner adds real records and, if needed, `[motion]` values whose
`source` names the run. The tolerance is one constant in `cycle_runs.rs` and this file;
changing it requires a new reason here.
