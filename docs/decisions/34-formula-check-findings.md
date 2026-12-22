---
issue: 34
summary: "Formula checks emit the shared form: `formulas::check` with 8 `FORMULA-*` rules, built in CI, sources tied to the formula records by a test, harness prints findings and writes JSON"
---

## CamCraftLabs#34 - Formula checks emit the shared finding form

**Decided.**

- The conversion lives in `crates/formulas/src/check.rs` (`formulas::check`), not in the harness. It takes a `Comparison` (label, CamCraft function, case count, largest relative difference, worst input) and returns a `findings::Finding`, or nothing when the difference is at most 1e-9.
- 8 rules, one for each check label of the harness: `FORMULA-SCALLOP-STEPOVER`, `FORMULA-SCALLOP-CUSP`, `FORMULA-ENGAGEMENT-ANGLE`, `FORMULA-ENGAGEMENT-WIDTH`, `FORMULA-MEAN-CHIP`, `FORMULA-CHORD-SAGITTA`, `FORMULA-SPINDLE-SPEED`, `FORMULA-TABLE-FEED`. Each has a why in plain machining terms, the source of the formula record (document and pdf page), a severity, and one or two fixes with trade-offs. A fix that depends on the user's job is marked "not sure".
- The measured value is the relative difference, the limit is the agreement bound. The location is the CamCraft function and the worst input.
- The harness (`harness/camcraft-oracle`) calls `formulas::check::findings` on its rows, prints each finding as text, and writes the JSON report when `FORMULA_FINDINGS_JSON` is set. It still fails only when a comparison could not be made.
- Tests: a seeded comparison for each rule must pass `Finding::validate` and its text must hold every field; a data test keeps each rule's source equal to its record in `data/formulas/formulas.jsonl`, checks the ref id and every author surname against `data/refs/refs.jsonl`, and ties each rule of a two-work record to one work; a test keeps the README example equal to the real output.

**Why.** The comparison logic needs a CamCraft clone and cannot run in CI, but the finding text and its sources can. Putting the conversion in a crate that CI builds means each rule has a test that runs on every PR. Severities: a wrong spindle speed, table feed or chip thickness can break a tool (`will fail`); a wrong stepover, engagement or chord error costs surface quality or accuracy (`costly`).

**Dropped.**
- One rule for each formula: the scallop and engagement checks have a forward and an inverse (or cusp-left) form with different consequences for the user, so they get their own ids.
- A new dependency from `formulas` to `findings`: it is a path crate of this workspace, with no new external dependency. A separate crate for the conversion was dropped as too small.
- Running the harness in CI: it needs a CamCraft clone (see CamCraftLabs#20). The seeded cases use the real numbers of `harness/camcraft-oracle/results.md`.
- Turning individual rules off for a job: the rule id is stable and printed; a switch waits for a tool that has job settings.

**Cost to change.** A new formula adds a record to `formulas.jsonl`, a label, a rule, and a harness row; the data test fails until the label and the record agree. A new field of the finding form needs a schema version change in `findings`.
