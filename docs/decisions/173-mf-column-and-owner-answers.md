## CamCraftLabs#173 - the machine file takes the MF column; the pocket source and the wall reading are accepted

Refs CamCraftLabs#173, #99, #172, #174. The owner answered the open questions of the run
part on CamCraftLabs#173 (comments of 2026-12-11): the serial starts with MF, TD10627 is
accepted as the pocket source (the order lists a 10-pocket ATC for the 770MX BT30), and the
"wall" reading of [173-run-sheet-measurement-slots.md](173-run-sheet-measurement-slots.md)
(PR #402, merged) is accepted. This PR takes those answers into the machine file, the tests
and the docs. It writes no run record: steps 1 to 8 stay with the owner's machine.

**Decided.**

- **The MF column.** `machines/tormach-770mx.toml` takes the MF column: `spindle.min_rpm`
  250 to 175 (UM10587 0626A p. 32, the low belt range's lowest speed); the feeds stay
  X/Y 300 and Z 250 in/min with the path limit 300 (already the MF numbers). The file's own
  `[sources]` note set this as the condition ("Lowered to 175 only when the owner says the
  serial starts with MF"); the owner said it. This supersedes the provisional
  stricter-of-two state of [99-770mx-machine-values.md](99-770mx-machine-values.md) for the
  values that depend on the prefix; travel and the spindle maximum never depended on it.
- **The column tests.** `tests/common/mod.rs` `prefix_column`: the column with no prefix
  named is the MF column now (the owner's answer is the default); `Some("ML")` stays the ML
  column. `tests/run_records.rs` keeps requiring the file to be the column the real records
  name: a record that names MF matches the file, a record that names ML moves a value and
  cannot pass while the file is at MF. `tests/machine_values.rs`: the rpm-minimum finding
  test moves to the 175 boundary (S150 fires, S175 does not).
- **The pocket source.** The `[sources]` note of `changer.pockets = 10` records the owner's
  acceptance: the machine was ordered with a 10-pocket ATC for the 770MX (BT30), which
  agrees with TD10627 Version 1220A p. 2 (the owner's comment on CamCraftLabs#173). The
  value does not change.
- **The wall reading.** The owner accepts the reading of
  [173-run-sheet-measurement-slots.md](173-run-sheet-measurement-slots.md): the wall is the
  thickness between the pocket and the stock edge, nominal 0.300 in per side. The run sheet
  blank 10 already words it that way ("the wall from the stock edge to the pocket wall"), so
  no file changes; the answer is recorded here, not in that PR's file (one PR, one file).
- **The docs to the answered state.** `docs/nc-sim-770mx-manual-values.md` (the owner
  answered; the table, the pocket section and the geometry checklist), `docs/nc-sim.md`
  (assumptions and "Remaining") and run sheet step 4 (write MF; stop and tell us if the
  plate says otherwise) say what the owner answered, with the date and the issue.

**Why.** The owner's answers close the last questions that blocked the machine file and
#174's column choice; the stricter-of-two state was explicitly provisional ("the serial
prefix can only relax the file", 99-770mx-machine-values.md). A run record is a fact about
a run that happened: this PR writes none, and the issue stays open with `needs-owner` until
the owner's records are on main.

**Dropped.** Leaving `min_rpm` at 250 until the first record names MF (the old run-sheet
wording committed the records and the file edit together): the owner answered the serial
question before the runs, and the file's own source note made the MF answer the condition.
A `serial_prefix` field in the machine file format: the column table and the record's
prefix already carry the answer, and a second home would need a reader change and could
disagree with the records. Editing 173-run-sheet-measurement-slots.md to mark the wall
question closed: one PR, one file; this file records the answer. Taking the ML column: the
owner said MF.

**Cost to change.** If a record's plate reading ever contradicts MF, the test fails ("must
be the column ... ML names"), and the fix is the ML column in the file (min_rpm 250, feeds
450/450/420) or a corrected record — one line per value in the file and its `[sources]`;
the `prefix_column` table already carries both columns.
