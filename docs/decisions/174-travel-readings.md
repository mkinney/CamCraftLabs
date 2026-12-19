---
issue: 174
summary: "the DRO reading of the travel runs 02 to 04 is compared with the simulated path (`checks = \"path.x_max\"`, `path.y_max`, `path.z_max`, within the instrument's resolution), and an accepted run without it is open; a run the machine refused needs no measurement; the settle tests no longer need an empty record folder"
---

## CamCraftLabs#174 - the DRO readings of the travel runs are compared with the simulated path

Critical: it decides when a run counts as settled (a check that could pass a bad
comparison), and it adds values to the run record format of
[99-run-record-prefix-and-gap.md](99-run-record-prefix-and-gap.md).

**Decided.**

- `checks` in a `[[measurement]]` takes three more keys: `path.x_max`, `path.y_max` and
  `path.z_max`, the largest X, Y or Z in program coordinates at the end of a simulated move.
  The comparison is the one of the peck gap: more than one `resolution` step apart is a
  difference, and the record must explain it with a cited page.
- An accepted run of 02, 03 or 04 without its key is open, like an accepted run of 08 or 09
  without `cycles.peck_clearance` (`settle::REQUIRED_CHECKS`). The blank records carry the
  keys, and a test holds them to that list.
- The path is compared only when nc-sim accepts the program. It claims no end point for a
  program that it refuses or does not simulate.
- A run that the machine refused needs no measurement. This narrows the rule of
  [174-settle-runs.md](174-settle-runs.md) for 08 and 09: a refused program has no gap to
  measure, so such a record could never settle. It is still open until `difference` explains
  why the machine refused what nc-sim accepts.
- The tests of `settle` that need "no real record" read a copy of the sample records, not
  the folder that the owner's records go into.

**Why.** The run sheet tells the owner what nc-sim expects the DRO to show (3.0000, 2.5000
and 3.0000 in), but the reading was not compared: a run that stopped at X 2.5 settled as
"agrees". And the first real record on file would have failed two tests of
`tests/settle.rs`, so done-means 3 could not pass as the tests stood.

**Dropped.** Comparing the reading with the nominal in the measurement's name: free text.
Reading the DRO after the last retract: `G53 Z0` ends at a machine position, and nc-sim takes
the work offsets as zero. Comparing the pockets of 10 and 11: nc-sim does not model the cut
part.

**Cost to change.** `run_record::CHECKABLE` and `RunRecord::measurement_differences` for the
keys, `settle::REQUIRED_CHECKS` for the programs, and the blank records of `RUN-SHEET.md`.
