---
issue: 663
summary: "rs274 comparison harness accepts checker finding status 1 but stops on execution failures before running the interpreter or comparison"
---

## CamCraftLabs#663 - Keep checker execution failures out of comparisons

**Decided.** The comparison runner accepts checker status 0 (completed without
errors) and 1 (completed with G-code errors). Every other checker status stops
the runner with exit 2 before the interpreter and comparison. The diagnostic
names the program and status. Partial local output remains for diagnosis;
retrying requires a fresh output directory. Use:
[checker status guide](../tools/postcheck-harness-status.md).

Opening the report is a separate gate. A redirection failure stops with exit 2
before the checker, interpreter and comparison, with a program-specific
diagnostic. Its shell status cannot be treated as checker finding status 1.

**Why.** The example documents distinct finding and input-error statuses.
The runner previously discarded all nonzero statuses with `|| true`, allowing
execution failures to reach comparison. A process that wrote parseable JSON
before failing could yield a successful comparison despite its failed status.
Synthetic subprocess regressions cover failures both with and without report
bytes, and verify that finding status 1 still produces a comparison.
An overlong report filename regression verifies that an output-open failure
never reaches the checker or interpreter.

**Dropped.** Refusing every nonzero status would prevent comparisons of faulty
programs, which are the purpose of this harness. Continuing after execution
failure or trusting available JSON would discard evidence of an incomplete
checker run. Report-schema validation and changes to the interpreter lane
are separate work; differences between completed reports remain non-blocking.

**Cost to change.** A future checker exit-status contract needs a corresponding
runner change and regression updates. No dependency, report format or GPL
boundary changes: rs274 remains an external program inside its container.

**Fold-in.** This shell/Python harness stays in Labs as described by
[the checker fold-in plan](663-post-checker.md). CamCraft's test tooling can
reuse the same distinction between findings and execution failures if it
adopts a comparison runner. The Rust checker and its CamCraft issue scope
are unchanged by this unit.
