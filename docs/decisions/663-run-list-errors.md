---
issue: 663
summary: "Refuse unreadable harness lists before reserving comparison output"
---

## CamCraftLabs#663 - Validate the harness list before starting a run

**Decided.** The shell comparison harness checks that its list can be read as
UTF-8 before reserving output or starting tools. Missing files, directories,
read failures and decoding failures return status 2 with a named input and a
retry hint. Program selection and comparison formats stay the same.

**Why.** The former shell read could call a directory an empty selection, leave
an output directory after a missing file, or start the build with invalid UTF-8.
Subprocess regressions exercise these cases in sh and Bash, with an absent output
parent and a build sentinel.

**Dropped.** Shell readability flags cannot check encoding or reliably reject
directories. This uses Python's standard library, already required by the harness.
It does not snapshot the list against concurrent modification.

**Cost to change.** A future snapshot must preserve literal filename boundaries
and the same list across checker and interpreter consumers. No dependencies or
control acceptance rules change. Recovery is documented in
`docs/tools/postcheck-run-list-errors.md`.

**Fold-in.** Move this harness check and its regressions alongside CamCraft's
postcheck test tooling. Draft CamCraft issue: "Validate rs274 harness list input
before creating output; retain status 2 and no-tool-start regressions." Broader
control facts, real interpreter comparisons and private-part runs remain on
CamCraftLabs#663. Only synthetic shell runs were used here.
