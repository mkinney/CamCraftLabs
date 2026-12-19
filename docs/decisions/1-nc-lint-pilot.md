---
issue: 1
summary: "nc-lint pilot: dialect rules as TOML data, rs274 read-back as a non-blocking lane"
---

## CamCraftLabs#1 - nc-lint pilot

Feasibility pilot for NeoTech/Camcraft#5884. Full results: [`docs/pilot-report.md`](../pilot-report.md).

### Rules are TOML data, read with `serde` and `toml`

**Decided.** Each control's dialect rules live in one TOML file (`rules/<control>.toml`), each rule being a verified fact in our own words, with manual and page, and one of 9 generic check kinds. The crate reads them with `serde` (derive) and `toml` 0.8, its only two dependencies. Unknown keys are errors: the rule table is split into the common keys and the check keys, and both parts use `deny_unknown_fields` (the checks without fields are empty struct variants, so they reject extra keys too).

**Why.** Adding a rule for a new control then needs no code: 20 rules for two controls fitted the 9 kinds. TOML is readable in review, and `serde` + `toml` are the usual Rust pair for it. Denying unknown keys keeps a misspelt optional key (`non_zero`, `scop`) from loading a rule that quietly checks less (test `rejects_a_misspelt_key`).

**Dropped.** Rules as Rust code: every rule would need a code change and a Rust reviewer. JSON or YAML: less readable for hand-written facts (JSON) or one more, larger dependency (YAML). `#[serde(flatten)]` of the check into the rule: it turns `deny_unknown_fields` off. A nested `[rule.check]` table: it would also work, but it changes the format of all 20 rules for no gain over the split.

**Cost to change.** Low. The rule format is one module (`rules.rs`); a different format or reader touches that module and the two rule files. CamCraft's maintainer decides on `serde` and `toml` at fold-in.

### Python helpers stay in `pilot/`

**Decided.** The pilot drivers (`pilot/run-pilot.py`, `pilot/seeded-faults.py`) are standard-library Python 3, run with `python3 -I`, and stay in `pilot/`. They are not part of the crate and do not move into CamCraft.

**Why.** They only run the CLI over a list of files and collect raw results for the report. The gate lane recommended for CamCraft is a `cargo test` that lints the goldens in-process, which needs no Python.

**Dropped.** Writing the drivers in Rust (an extra binary or `xtask` for throwaway pilot glue). A shell-only driver (the per-file loops and result files are easier to read in Python).

**Cost to change.** None for fold-in: the drivers are left behind. If a CamCraft lane wants the read-back driver, it is rewritten as a Rust test.

### How a fact becomes a failing rule

**Decided.** A rule is an `error` (it fails the gate) only when (a) the fact is `verified` in the knowledge graph, (b) a check kind expresses it, (c) it has a seeded-fault test that makes it fire, and (d) it gives 0 findings on the full golden and catalog corpus, or each finding is triaged as a real bug. Otherwise it is a `warning`. An unverified fact is never more than a warning. Facts that depend on control parameters are stated "with default parameters", because a post must not rely on parameters.

**Why.** The gate is only useful if it has no false positives. The pilot's 20 rules met all four conditions: 0 findings and 0 false positives on 58 programs, each rule firing in a test, and 7 of 8 seeded faults caught.

**Dropped.** Promoting all verified facts straight to errors (no corpus check: one bad rule blocks every PR). Warnings only (it never blocks, so it is not a gate).

**Cost to change.** Low. Severity is one key per rule; the criteria are review policy, not code.

### rs274 read-back is a non-blocking lane

**Decided.** The independent read-back with LinuxCNC `rs274` (GPL) runs as an external program in a throwaway container (`pilot/rs274-readback.sh`, ssh host or `-` for the local docker). In CamCraft it should be a non-blocking (scheduled or label-triggered) lane, compared against the CL toolpath, with the noise list as reviewed data. A noise entry matches a message prefix plus an exact G code or a block prefix; nothing looser. It becomes blocking only after a few weeks with 0 unexplained issues.

**Why.** It needs docker and a GPL tool, which a normal `cargo test` must not need. Of 129 rs274 complaints, 127 were dialect noise and 2 were one open item. It catches what lint cannot see (a wrong arc centre), but only as an independent second check. Exact noise matching keeps an over-broad entry from hiding a real error.

**Dropped.** Making read-back blocking now (too much dialect noise in probing and 5-axis programs). Vendoring or linking LinuxCNC code (GPL; AGENTS.md forbids it). Matching noise by substring (`G31` would also hide `G31.1`; an empty block matched every block).

**Cost to change.** Medium. A blocking lane needs a prebuilt rs274 image in CI, a CL-toolpath comparison instead of the NC-text one, and a few weeks of clean runs.
