---
issue: 34
summary: "cl-check emits the shared form: 5 `CLCHECK-*` rules, `--format`, seeded case per rule, README example kept equal by a test"
---

## CamCraftLabs#34 - cl-check emits the shared finding form

**Decided.** cl-check converts each of its five finding kinds to `findings::Finding` (`crates/cl-check/src/advice.rs`). Rule ids: `CLCHECK-GOUGE`, `CLCHECK-RAPID-GOUGE`, `CLCHECK-STOCK-TO-LEAVE`, `CLCHECK-SIM-GOUGE`, `CLCHECK-LEFTOVER`. Severity: a rapid through the part is `unsafe` (a crash); a gouge and a simulated gouge are `will fail` (scrapped part); stock-to-leave not kept and leftover are `costly`. The measured value is the depth of the finding; the limit is the tolerance that decided it (for a gouge, the larger of the gouge tolerance and the operation's own path tolerance). Each rule has two fixes with a trade-off; the second is marked not sure, because the tool cannot see the job. The source is `docs/clcheck-report.md`, the pilot report, since the checks come from our own design and not from a manual or an ncfact.

**Decided.** `cl-check run --format brief|text|markdown|json`. `brief` is the old report and stays the default. The other three print the shared form, most serious first; `--json <file>` still writes the old per-case report. An NC finding has file and NC line; a CL finding (before the post) has a CL move index in the detail and no line, since it is not an NC line; a simulation finding has no file and no line, only the region.

**Decided.** A test seeds one finding for each rule and checks that the text and Markdown renderings contain every field, that rule ids are unique, and that the README example equals the real rendering. The README claim that cl-check already reported in this form was wrong on `main`; it is corrected.

**Why.** One form means that a machinist reads cl-check the same way as nc-lint, and the web pages and PR comments need no cl-check code. The oracles (OpenCAMLib, CAMotics) need containers and are not run in CI, so the seeded cases build the findings directly; the conversion is the new code.

**Dropped.** Changing the old `Finding` type of cl-check to the shared one: its `kind`, `at` and `count` are the pilot's report and `--json` consumers depend on them, so it converts instead. A fix suggestion computed from the numbers (for example a new retract height): the check does not know the retract plane, and a wrong number is worse than none. A source with a page: no manual states these limits; they are tolerances of the case file.

**Cost to change.** A new finding kind needs a branch in `guide()` (the compiler points to it) and an entry in `ALL_KINDS`. Renaming a rule id breaks users who turn rules off.

**Not done here (remains on CamCraftLabs#34).** The formula checks: the `formulas` crate is a set of oracle functions with no check that reports to a user; the one check that uses them (the CamCraft cross-check in `harness/camcraft-oracle`) has no findings output yet. Machinability (#33), review-tui (#31) and the web pages (#27) consume the form on their own issues.
