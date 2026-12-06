## CamCraftLabs#9 - nc-lint: Tormach PathPilot and LinuxCNC rule sets

First two controls after the pilot (CamCraftLabs#1). Results: the section "Added controls" in [`docs/pilot-report.md`](../pilot-report.md).

### Scope: PathPilot and LinuxCNC now, the other controls later

**Decided.** This PR adds `rules/tormach-pathpilot.toml` (22 rules) and `rules/linuxcnc.toml` (26 rules), mill only, and stops there. GRBL / grblHAL / FluidNC, Heidenhain, Sinumerik and Mach4 stay open on CamCraftLabs#9.

**Why.** The issue's "done means" names these two. Both are word-address dialects that the existing tokenizer reads, and rs274 can read them back, so they test the method without a new reader. Heidenhain and Sinumerik need a new tokenizer (pilot report, "Cost per added control").

**Dropped.** All six controls in one PR: too large for one review, and three of them need new reader code.

**Cost to change.** None: each further control is one more rule file, target rows and seeded faults.

### Facts come from the kg, not from CamCraftLabs#2

**Decided.** Each rule is a fact that `kg --verified` returns for `tormach-pathpilot` (doc `KB-1100MX-Programming`) or `linuxcnc` (`LinuxCNC-2.9.7-Docs-ch11`, one fact from `-ch9-remap`), restated in our own words with doc and PDF page.

**Why.** The CamCraftLabs#2 data (PR #12) is not merged on `main`, so this PR cannot depend on it. The issue allows the kg with a citation in that case. The LinuxCNC pages were read with `kg --page` for the facts that became new check kinds (p929, p963, p965). The kg has no page text for the Tormach documents, so the Tormach rules rest on the kg's verified flag; where a Tormach fact has a LinuxCNC twin, rs274 was used as a second check (seeded faults).

**Dropped.** Unverified facts (none were needed). Lathe and plasma facts (the corpus is mill only). Facts that need state nc-lint does not track: the exit move after G40 (no arc, long enough), R below Z in a cycle, the YZ-plane limit on G41/G42, a new F after G94/G95.

**Cost to change.** Low. When CamCraftLabs#2 lands, each rule's `source` can be matched against its fact id; the rule text does not change.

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

**Why.** T1-T30 missed the Tormach probe T99 and T255 (harness noise, 14 errors in 7 files); 1000 is the PathPilot mill limit (TORMACH-PP-22). The pilot's own Fanuc/Haas run at `2102d7b` gives byte-identical `lint.txt` and `readback.txt` with the new engine and the new table. M207/M210 are PathPilot through-spindle-coolant codes (kg: TC-Supported-M-Codes-Reference p1) that stock LinuxCNC rejects above M199; each entry matches one exact code.

**Dropped.** A second copy of the drivers for the new study. One noise entry for "M-code greater than 199" on any block (it would hide a real bad M code).

**Cost to change.** None at fold-in: the drivers stay behind.

### A rule is a warning when rs274 accepts its seeded fault

**Decided.** Four rules are `warning`: `TORMACH-PP-02` (bare G0), `TORMACH-PP-09` and `LINUXCNC-11` (G53 with cutter compensation on), and `LINUXCNC-26` (M6 with no earlier T). The other 44 are `error`. A comment above each warning rule says why.

**Why.** All four meet the pilot's four conditions for an error: the fact is verified, a check kind expresses it, it has a seeded-fault test, and it gives 0 findings on the corpus. But LinuxCNC rs274 2.9.4 runs each seeded fault without an error, and PathPilot is built on that interpreter. When the manual and the interpreter disagree, an error rule could fail a program that runs. This is the stricter reading of the pilot policy; the pilot had no case where the independent reader disagreed with a fact.

**Dropped.** Keeping the four as errors because the manual says so. Dropping them: each still finds code that the manual calls wrong.

**Cost to change.** One `severity` key per rule. A run on a real PathPilot or LinuxCNC machine can settle each one.
