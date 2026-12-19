---
issue: 99
summary: "770MX run record: each measurement has its instrument resolution; a peck gap measurement checks `cycles.peck_clearance` and differs beyond one resolution step; `serial_prefix` (MF or ML) in a real record makes the test require that manual's spindle minimum and feed column in the machine file"
---

## CamCraftLabs#99 - run record: resolution, peck gap check, serial prefix

Critical because the run record is a data format that later work reads (#174), and the
serial prefix decides limits in the machine file (machine output safety).

**Decided.**

- **Resolution.** Each `[[measurement]]` has `resolution`, the smallest step its instrument
  reads, in its `unit`, above zero. CamCraftLabs#173 step 7 asks for "the instrument and its
  resolution"; the format had no place for it. The one sample record with a measurement
  takes `resolution`; no real record exists, so nothing else changes.
- **Peck gap.** A measurement may name the machine-file value it checks:
  `checks = "cycles.peck_clearance"` (the only key for now; the reader refuses any other, and
  a unit other than `in` or `mm`). `RunRecord::measurement_differences` compares it with
  the file value, converted to the record's unit. More than one resolution step apart is a
  difference, and then `difference` must explain it, as for accepted against refused. The
  tolerance is the owner's own instrument, not a number we chose. The run sheet's blank
  records for programs 08 (G73) and 09 (G83) carry the key. Part sizes (programs 10 and 11)
  check nothing: nc-sim does not model the cut width, so it has no value to compare.
- **Serial prefix.** A record may say `serial_prefix = "MF"` or `"ML"`. The real records
  must agree on one. When they name one, `tests/run_records.rs` and
  `tests/machine_values.rs` require the machine file's spindle minimum and feed limits to
  be that manual's column in
  [nc-sim-770mx-manual-values.md](../nc-sim-770mx-manual-values.md) (MF: 175 rpm, path and
  X/Y 300, Z 250 in/min; ML: 250 rpm, path and X/Y 450, Z 420 in/min). With none named,
  the stricter-of-two values stay. This follows
  [99-770mx-machine-values.md](99-770mx-machine-values.md) ("the serial prefix can only
  relax the file"); it adds only the test that holds the file to it.

**Why.** The open questions of #99 that need the owner come back in the run records. With
these fields, the answer and the check arrive in the same commit: the test says which
lines of the machine file to change and fails until they are changed.

**Dropped.** A separate owner-answer file for the prefix: it would sit apart from the runs
it belongs to. A fixed tolerance for the peck gap: no source gives one.

**Cost to change.** A field in `run_record.rs`, its blank in `RUN-SHEET.md`, and the
column table in `tests/common/mod.rs`.
