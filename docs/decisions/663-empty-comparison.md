---
issue: 663
summary: "Refuse empty postcheck comparison selections before writing a report"
---

## CamCraftLabs#663 - Require a selected comparison program

**Decided.** An empty or comment-only comparison list returns status 2 with a
named diagnostic before creating output or replacing `compare.json`. Completed
comparisons keep their non-blocking status 0, including disagreements.

**Why.** Previously an empty selection returned success and wrote empty results,
which could be mistaken for a completed check and overwrite earlier evidence.
Synthetic CLI regressions reproduce both cases without external software.

**Dropped.** Treating zero selected programs as a successful no-op: the harness
exists to compare evidence for a program. Deleting old reports on failure would
destroy evidence; callers must honor the exit status.

**Cost to change.** Callers relying on empty batches must skip invocation or
provide a program. No dependency or report schema change. Fold into CamCraft's
postcheck test harness with the CLI regressions; no runtime linkage to rs274.
The broader CamCraftLabs#663 control coverage and interpreter runs remain.
