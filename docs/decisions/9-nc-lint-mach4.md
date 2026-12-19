---
issue: 9
summary: "nc-lint Mach4 mill rule set: 10 rules, one new check kind `only_g_code`, lint only (no rs274 read-back)"
---

## CamCraftLabs#9 - nc-lint: Mach4 mill rule set

Third slice of CamCraftLabs#9, after PathPilot and LinuxCNC (the file [9-nc-lint-pathpilot-linuxcnc.md](9-nc-lint-pathpilot-linuxcnc.md)). Results: the section "Mach4" in [`docs/pilot-report.md`](../pilot-report.md).

### Scope: Mach4 mill only; GRBL stays with CamCraftLabs#26

**Decided.** This PR adds `rules/mach4.toml` (10 rules) and nothing for other controls. Left on CamCraftLabs#9: Heidenhain (Klartext and ISO) and Siemens Sinumerik. GRBL / grblHAL / FluidNC are not worked here.

**Why.** Mach4 is a word-address control, so it needs a rule file and no new reader. GRBL already has rules and a simulator read-back under CamCraftLabs#26 (PR #49, merged), and that issue has its own "done means", so taking it here would duplicate work. Heidenhain and Sinumerik need a new tokenizer: a separate and larger piece.

**Dropped.** Mach3 (its own control with its own facts, no rule set requested). Mach4 lathe (the CamCraft goldens are mill). Doing Sinumerik in the same PR: too large for one review.

**Cost to change.** None: each further control is one more rule file, one family row and its faults.

### Rules come only from verified facts that a check can express

**Decided.** Each rule is a `verified` fact of `data/ncfacts/mach4.jsonl`, in our own words, with the PDF page of the ncfacts row (doc id `Mach4 Mill Programming Guide`). Ten facts were chosen: G4 needs P/X/U and stands alone (p17), G54.1 needs P (p45), G65 needs P (p47), G66 needs P (p48), M98 needs P (p86), M62-M65 need P (p84), an arc takes R or I/J/K and not both (p15), G93 needs F in every feed block (p54), one M per block (p10), G11 alone (p30).

**Why.** The Mach4 manual differs from Fanuc where a Fanuc-style rule would be wrong: several G codes of one modal group may share a block (p10), and decimal points are optional (p10). So the rules the Fanuc and Haas sets use for those two are left out on purpose. A rule that the manual contradicts would fail correct programs.

**Dropped.** G80 alone in its block (the manual only recommends it, and CamCraft's own post writes `G17 G90 G54 G40 G80` on one line, so it would be a finding on every golden). G68 only in G17, G87 with G99, and `P` limits of G54.1 (1-248) and G10 L20 (0-248): they need a plane state or a per-trigger word range that nc-lint does not have. A `P` range on every P word would be wrong, since P is a dwell time or a subprogram number elsewhere.

**Cost to change.** Low: the rule text stays; only a later check kind could replace the dropped items.

### One engine addition: `only_g_code`

**Decided.** A new check kind `only_g_code` with `codes`: a block with one of those codes and any other G code is a finding. It is data-driven and takes any codes, so a later control can reuse it. It covers MACH4-02 (G4, error) and MACH4-10 (G11, warning).

**Why.** None of the existing kinds says "no other G code in the block": `same_group` needs a list of codes in one modal group, and G4 is in group 0 with codes that may share a block. Two rules need it, so a kind is cheaper than hard-coding.

**Dropped.** A `same_block` list on `requires_word` (a larger change for two rules). A hard-coded G4/G11 test in `check.rs`.

**Cost to change.** Low; `rules.rs` and `check.rs` only (about 15 lines), with a unit test in `check_tests.rs`.

### G11 is a warning

**Decided.** `MACH4-10` has severity `warning`. The other nine are `error`.

**Why.** The manual says G11 "should" be on its own line (p30), which is advice, not a refusal by the control. The pilot's policy: an error only when the control rejects the code or the manual says it is wrong. The warning has no seeded fault in the lane (the lane counts only errors as caught); its fault is the Rust test.

**Dropped.** Making it an error: a program that runs on Mach4 could fail a gate.

**Cost to change.** One `severity` key.

### Lint only: no rs274 read-back for Mach4

**Decided.** The family row for Mach4 has `readback = false`. `synth_mach4.nc` joins the family (it was caught by the generic `synth_*` row before, which has no rules). Mach3 stays "no rule set yet".

**Why.** rs274 reads LinuxCNC's dialect. Mach4 is a different control with its own codes, parameters and number rules (decimal points are optional, p10), so differences would show up as errors that say nothing about the post; this was not measured. A read-back would report noise that is not about the post, and it would hide real problems behind a growing noise list. No independent Mach4 interpreter is known that we may run in a container.

**Dropped.** Running rs274 on Mach4 programs and noise-listing everything. Marking the whole family as a pass.

**Cost to change.** A key in `lane/families.toml`, once an independent reader exists.

### Seeded faults: nine on real goldens, ten in Rust

**Decided.** `lane/seeded-faults-mach4.toml` (a new file, because `seeded-faults-controls.toml` would pass the 400-line limit; the workflow gets its own `--faults`) holds nine faults on `mach4/contour_disc_hole.nc`, one for each `error` rule. `crates/nc-lint/tests/mach4.rs` seeds one fault per rule (all ten) into a clean program, and checks the severities. The existing lane unit test already fails when an `error` rule has no lane fault.

**Why.** Same method as CamCraftLabs#7 and the earlier slices: the lane fault shows the rule fires in real post output; the Rust test runs with no checkout.

**Dropped.** Faults on other goldens: one golden shows the rule fires, and the others would only repeat it.

**Cost to change.** None.
