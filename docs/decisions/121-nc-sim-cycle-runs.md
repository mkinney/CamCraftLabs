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

**Cost to change.** The owner adds real records and, if needed, `[motion]` values whose
`source` names the run. The tolerance is one constant in `cycle_runs.rs` and this file;
changing it requires a new reason here.
