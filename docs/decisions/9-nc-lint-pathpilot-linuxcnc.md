---
issue: 9
summary: "nc-lint: Tormach PathPilot and LinuxCNC rule sets (ncfacts and verified facts, small engine additions, warning when rs274 disagrees)"
---

## CamCraftLabs#9 - nc-lint: Tormach PathPilot and LinuxCNC rule sets

First two controls after the pilot (CamCraftLabs#1). Results: the section "Added controls" in [`docs/pilot-report.md`](../pilot-report.md).

### Scope: PathPilot and LinuxCNC now, the other controls later

**Decided.** This PR adds `rules/tormach-pathpilot.toml` (22 rules) and `rules/linuxcnc.toml` (26 rules), mill only, and stops there. GRBL / grblHAL / FluidNC, Heidenhain, Sinumerik and Mach4 stay open on CamCraftLabs#9.

**Why.** The issue's "done means" names these two. Both are word-address dialects that the existing tokenizer reads, and rs274 can read them back, so they test the method without a new reader. Heidenhain and Sinumerik need a new tokenizer (pilot report, "Cost per added control").

**Dropped.** All six controls in one PR: too large for one review, and three of them need new reader code.

**Cost to change.** None: each further control is one more rule file, target rows and seeded faults.

### Facts: verified, then checked against ncfacts

**Decided.** Each rule is a verified fact for `tormach-pathpilot` (doc `KB-1100MX-Programming`) or `linuxcnc` (`LinuxCNC-2.9.7-Docs-ch11`, one fact from `-ch9-remap`), restated in our own words with doc and PDF page. The rule files were written before the ncfacts data (CamCraftLabs#2) reached `main`. After the merge, the `data/ncfacts/linuxcnc.jsonl` and `data/ncfacts/tormach-pathpilot.jsonl` files were used as a check.

**Why.** The ncfacts spot-check found matching facts, with the same PDF page, for LINUXCNC-11 (G53 with cutter compensation, p954) and TORMACH-PP-06 (G30 conflicts with cutter compensation). The order-of-execution facts that `same_block` relies on are in ncfacts too, as subject `order-of-execution`: steps 1-6 (G93/G94 before F, S, T) and steps 14-17 (G40-G42) for LinuxCNC, and the execution-order list for PathPilot. The doc ids differ (the rule files use short ids, ncfacts uses the full document names); the page numbers are PDF pages in both. The LinuxCNC pages for the new check kinds (p929, p963, p965) were read in the page text. There is no page text for the Tormach documents, so the Tormach rules rest on the verified flag; where a Tormach fact has a LinuxCNC twin, rs274 was used as a second check (seeded faults).

**Dropped.** Unverified facts (none were needed). Lathe and plasma facts (the corpus is mill only). Facts that need state nc-lint does not track: the exit move after G40 (no arc, long enough), R below Z in a cycle, the YZ-plane limit on G41/G42, a new F after G94/G95.

**Follow-up.** A full machine cross-check of every rule `source` against its ncfacts fact needs one shared doc id (CamCraftLabs#10 or CamCraftLabs#32). Only the spot-check above is done.

**Cost to change.** Low: the rule text does not change; only the `source` doc id may.

### Four small engine additions instead of new code per rule

**Decided.** `requires_word` gains `positive` (value > 0) and `state` (only while a modal state holds); a new state `inverse_time` (G93); `word_range.max` is optional; two new check kinds, `axis_after_cancel` (axis words after G80 without a new motion code, with an exempt list in the rule data) and `program_end` (M2/M30, or `%` wrapping). The reader now treats G38.2 to G38.5 as probe moves (as G31 already was) and G41.1/G42.1 as cutter compensation on.

**Why.** 32 of the 48 rules fit the 9 pilot kinds as they were; the other 16 needed one of these. Each addition is a few lines and is driven by data, so later controls can reuse it. The exempt codes of `axis_after_cancel` are in the TOML, not in code, so a control with other axis-word codes needs no code change. The G38.x change was found by the read-back: rs274 reports `STRAIGHT_PROBE`, and nc-lint had read G38.x blocks as rapids.

**Dropped.** One check kind per rule. A hard-coded exempt list. Treating "axis words with no motion mode" at program start as an error too (p929 allows a modal G code "in effect"; the start-up motion mode is not stated in the cited pages, so only the G80 case of p965 is checked).

**Cost to change.** Low; `rules.rs` and `check.rs` only. Issue CamCraftLabs#10 may move the rule data to JSON: the new keys are plain scalars and lists and map one to one.

### Seeded faults: one Rust test per rule, plus real programs through rs274

**Decided.** `crates/nc-lint/tests/controls.rs` seeds one fault per rule into one clean program and checks that the rule fires on that line; it also fails if a rule has no fault. `pilot/controls/seeded-faults.py` puts one fault per rule into real CamCraft goldens and runs both nc-lint and rs274 on each.

**Why.** The Rust test runs in `cargo test` with no docker and moves with the crate. The script shows which manual facts the independent interpreter also enforces, which checks the facts themselves.

**Dropped.** Only the script (not in CI). Only the Rust test (no independent check of the facts).

**Cost to change.** The Rust test moves with the crate at fold-in. The script stays in `pilot/` like the pilot drivers.

### Harness: one target list per study, a larger tool table, two noise entries

**Decided.** `pilot/run-pilot.py` and `pilot/rs274-readback.sh` take an optional target list (and results directory); the new list is `pilot/controls/targets.tsv` (70 programs at CamCraft `2c189627b`). The rs274 tool table is now T1-T1000. `pilot/rs274-noise.toml` gains two exact entries, PathPilot M207 and M210.

**Why.** T1-T30 missed the Tormach probe T99 and T255 (harness noise, 14 errors in 7 files); 1000 is the PathPilot mill limit (TORMACH-PP-22). The pilot's own Fanuc/Haas run at `2102d7b` gives byte-identical `lint.txt` and `readback.txt` with the new engine and the new table. M207/M210 are PathPilot through-spindle-coolant codes (ncfacts: TC-Supported-M-Codes-Reference p1) that stock LinuxCNC rejects above M199; each entry matches one exact code.

**Dropped.** A second copy of the drivers for the new study. One noise entry for "M-code greater than 199" on any block (it would hide a real bad M code).

**Cost to change.** None at fold-in: the drivers stay behind.

### A rule is a warning when rs274 accepts its seeded fault

**Decided.** Four rules are `warning`: `TORMACH-PP-02` (bare G0), `TORMACH-PP-09` and `LINUXCNC-11` (G53 with cutter compensation on), and `LINUXCNC-26` (M6 with no earlier T). The other 44 are `error`. A comment above each warning rule says why.

**Why.** All four meet the pilot's four conditions for an error: the fact is verified, a check kind expresses it, it has a seeded-fault test, and it gives 0 findings on the corpus. But LinuxCNC rs274 2.9.4 runs each seeded fault without an error, and PathPilot is built on that interpreter. When the manual and the interpreter disagree, an error rule could fail a program that runs. This is the stricter reading of the pilot policy; the pilot had no case where the independent reader disagreed with a fact.

**Dropped.** Keeping the four as errors because the manual says so. Dropping them: each still finds code that the manual calls wrong.

**Cost to change.** One `severity` key per rule. A run on a real PathPilot or LinuxCNC machine can settle each one.

### A state set in the same block counts, per rule (`same_block`)

**Decided.** `forbidden_while` gets an optional `same_block` key. With it, a G41/G42/G41.1/G42.1 (`cutter_comp`) or G93 (`inverse_time`) in the block itself counts, as well as the state before the block. It is set on the LinuxCNC and PathPilot rules whose codes run after compensation or feed mode: G28/G30, G53, the work offsets, G38.x and the canned cycles (LINUXCNC-09 to -14 and -16; TORMACH-PP-06, -09, -10, -13, -14). So `G93 G81 ...` and `G41 D4 G81 ...` are now flagged. A G40 or G94 in the block still cancels the earlier state first, as before. A setter code does not trigger its own state in its own block, so `G41` alone is not "compensation on twice". The loader rejects `same_block` on `canned_cycle` and `arc_motion`, where no block code sets the state in this sense.

**Why.** The review of CamCraftLabs#16 found that `G93 G81` and `G41 G81` gave no finding, because the check read only the state before the block. Both controls run a block's words in a fixed order, not left to right: feed mode and cutter compensation come before work offsets, G28/G30 and motion (LinuxCNC-2.9.7-Docs-ch11 p.927-928; KB-1100MX-Programming p.3, both verified, and present in ncfacts as `order-of-execution`). Not confirmed with rs274.

**Dropped.** Using the state after the block for every rule. That would make `G41` fire "compensation on twice" on itself, and it would change the Fanuc rules: FANUC-0IF-MC-08 (plane change under G41/G42) has no order-of-execution fact behind it, so a plane code in the block that starts compensation is not known to be an error. The Fanuc and Haas rules keep the state before the block (a unit test checks FANUC-0IF-MC-08).

**Cost to change.** One key per rule. A control with another execution order sets or leaves out the key in its rule file.

### The lane covers the two new rule sets

**Decided.** After CamCraftLabs#14 (the lane) merged, `lane/families.toml` maps `tormach/**`, `inch/tormach/**`, `synth_tormach.nc` and the `wrapped` catalog program to `tormach-pathpilot`, and `linuxcnc/**` and `synth_linuxcnc.nc` to `linuxcnc`. Mach3/Mach4 stay unmapped. The faults are in a new file, `lane/seeded-faults-controls.toml`: the study's faults on the same lines of the same goldens, one per `error` rule, plus four same-block cases. `nc-lint lane --faults` may now be given more than once, and the workflow passes both files. At CamCraft `2c189627b`: 118 programs linted, 0 findings, 68 of 68 seeded faults caught.

**Why.** The new rule sets are only useful as a gate if the nightly lane runs them. A second file keeps each file under 400 lines. The four warning rules have no lane fault, because the lane counts a fault as caught only when its rule fires as an error; their faults stay in `tests/controls.rs`. A unit test now also rejects a lane fault for a warning rule.

**Dropped.** Read-back for the new programs, apart from the three baselines that the lane already read back. Some Tormach goldens use T99, and `lane/readback.sh` has a T1-T30 tool table, so they would give harness noise. The study read them back with T1-T1000 (`pilot/rs274-readback.sh`). Widening the lane's table and turning `readback` on is a follow-up that needs one end-to-end script run.

**Cost to change.** Data only: `readback = true` on the two families and a larger tool table in `lane/readback.sh`.

### Small fixes from the review

**Decided.** A work offset change to G59.1-G59.3 now forgets the position, like G54-G59 (the read-back would otherwise keep stale positions). `program_end` on an empty program reports line 1, not line 0.

**Why.** LINUXCNC-12 names G59.1-G59.3, and LinuxCNC is now a target. Line 0 does not exist in a file.

**Cost to change.** None.
