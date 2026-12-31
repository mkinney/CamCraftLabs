# nc-lint lane over CamCraft goldens and catalog

The lane for CamCraftLabs#7, extended beyond the pilot by CamCraftLabs#125. It follows the nc-lint pilot (CamCraftLabs#1, [pilot report](pilot-report.md)) and NeoTech/Camcraft#5884. Each night it lints every posted program in a NeoTech/Camcraft checkout (`crates/app/tests/golden/nc/**`, `examples/catalog/**`) with the generated rule set of the program's post family. It fails on `error` findings. Every generated rule also carries a clean and a faulty program in its spec; tests check that the rule does not fire on the first and does fire on the second.

## Parts

| Part | What it is |
|---|---|
| [`lane/families.toml`](../lane/families.toml) | Data. For each post family: path patterns, its rule set (or none), and whether the program goes into the read-back job. The first family that matches wins. `machines` limits a family to the catalog cases whose `case.toml` names one of these machines: `examples/catalog/2d` holds programs of more than one control (CamCraftLabs#1167). A program that no family matches is listed as "not mapped" in the report and in the output. |
| [`rules/generated/spec/*.toml`](../rules/generated/spec), [`rules/generated/*.toml`](../rules/generated) | Data. A spec per control holds the reviewed checks, cited `ncfacts` claims and one clean and one faulty program per rule; the generator writes the rule set. `every_rule_has_facts_and_a_test_that_fires_it` checks all 140 rules. |
| `crates/nc-lint/src/lane.rs`, `lane_report.rs`, `glob.rs` | Code. The checkout walk, the family lookup, lint, optional seeding and the Markdown report. These use only `lint` and `RuleSet` from the rest of the crate. |
| `nc-lint lane <checkout>` | CLI. Options: `--partial`, `--rules-dir <dir>`, `--faults <file>` (may be given more than once), `--report <md>`, `--label <text>`, `--list-readback`. Exit codes: 0 pass, 1 fail, 2 usage or I/O error. |
| [`lane/readback.sh`](../lane/readback.sh) | The non-blocking rs274 read-back over the programs marked `readback = true`. It runs on a docker host: this machine (`-`) or one reached by ssh. |
| [`.github/workflows/nightly.yml`](../.github/workflows/nightly.yml) | The nightly workflow at 03:41 UTC (the `lint`, `readback` and `grbl-readback` jobs; CamCraftLabs#860 folded them from `nclint-lane.yml`, and the old files' 03:23 clock became the one clock of the folded workflow). It also runs on `workflow_dispatch` (input: CamCraft ref) and on PRs that touch the lane. CamCraft is cloned read-only (sparse, no credentials kept). Jobs: `lint` (the gate) and `readback` (`continue-on-error`). Artifacts: `nclint-lane-report` and `nclint-lane-readback`. |

The `lint` job runs the generated lane. Then it copies the goldens and the catalog, removes `Q` from the `G73` block of the copied `drill_peck.nc`, and checks that `nc-lint lane` exits 1 on the copy with `FANUC-0IF-MC-06` at the line of that block. This is the "a seeded fault in a copy of a golden makes it fail" check from the issue, done end to end through the exit code.

### Run it locally

```sh
git clone --filter=blob:none --sparse https://github.com/NeoTech/Camcraft.git <dir>
git -C <dir> sparse-checkout set examples/catalog crates/app/tests/golden/nc
git -C <dir> checkout <ref>              # main, a branch, a tag or a commit
cargo build --release
target/release/nc-lint lane <dir> --partial --rules-dir rules/generated \
  --report lane-report.md --label "<ref>"
sh lane/readback.sh <dir> readback-out <ssh-host>|-     # optional, needs docker
```

## Rule levels

A rule is `error` only when all of these hold. Otherwise it is `warning`. This is the policy from the pilot (decision "How a fact becomes a failing rule" in [1-nc-lint-pilot.md](decisions/1-nc-lint-pilot.md)):

1. **Verified.** The facts behind the rule are verified in `ncfacts`, at the manual and page the rule cites.
2. **Clean and fault.** The spec holds one clean and one faulty program for the rule. `every_rule_has_facts_and_a_test_that_fires_it` checks that the rule does not fire on the clean program and does fire on the faulty one.
3. **Zero findings.** The rule gives no findings on the whole golden and catalog set, or each finding is triaged as a real CamCraft bug. The nightly run checks this: an `error` finding fails it. Exit status 3 (no error, but a program or a part of it was not checked) does not fail the run: the report lists each one under "Not checked", and the run shows a notice.

When a nightly run fails on a new finding, there are three outcomes. (a) It is a real post bug: file it on CamCraft. (b) The rule is wrong or too broad: fix the rule, or set `severity = "warning"` and record why in the PR. (c) The family table is wrong: fix `lane/families.toml`.

The pilot's 20 rules met the three conditions on CamCraft `main` at `2c189627b`, so all 20 stayed `error`. No pilot rule was demoted.

The generated Tormach PathPilot and LinuxCNC sets have 48 rules: 44 `error` and 4 `warning`. The 4 are warnings because LinuxCNC rs274 runs their faulty programs without an error, so the manual and the interpreter disagree ([9-nc-lint-pathpilot-linuxcnc.md](decisions/9-nc-lint-pathpilot-linuxcnc.md)). The nightly lane counts only `error` findings; those four checks remain covered by their generated spec tests.

### Verification audit (ncfacts, read-only, 2026-12-06)

Each pilot rule was checked against the cited `ncfacts` records, read-only. For every rule, a fact exists at the cited manual and page and says what the rule checks. Two rules needed more than the cited fact:

- **HAAS-NGC-MILL-05** (G43/G44 need a non-zero H). The cited fact (96-8210-RevV-2025-12 p.380) says only that G43/G44 need an H word. The "non-zero" part comes from two other verified facts: H0 cancels the active tool length offset (Mill-ProgrammingWorkbook-2015 p.31), and G43/G44 are cancelled by H0 (96-8210-RevV-2025-12 p.387). A G43 with H0 therefore applies no length offset.
- **HAAS-NGC-MILL-09** (canned cycle needs Z). The rule cites G81 (p.409). The other cycles in its trigger list each have a verified "requires Z" fact on their own page: G73 p.403, G74 p.405, G76 p.405, G77 p.407, G82 p.411, G83 p.412, G84 p.415, G85 p.416, G86 p.417, G89 p.418 (all 96-8210-RevV-2025-12).

| Rule | ncfacts fact | Source |
|---|---|---|
| FANUC-0IF-MC-01 | X, Y `needs_decimal_point` | D74F-0210-PB11-02.1-2018 p.98 |
| FANUC-0IF-MC-02 | PS0074 `alarm_if` O outside 1 to 9999 | B-64697EN/01 p.414 |
| FANUC-0IF-MC-03 | G01 `requires_word` F | D74F-0210-PB11-02.1-2018 p.99 |
| FANUC-0IF-MC-04 | PS0011 `alarm_if` F zero | B-64697EN/01 p.410 |
| FANUC-0IF-MC-05 | PS0022 `alarm_if` no R and no I/J/K | B-64697EN/01 p.411 |
| FANUC-0IF-MC-06 | PS0045 `alarm_if` Q missing or zero in G73/G83 | B-64697EN/01 p.412 |
| FANUC-0IF-MC-07 | PS0044 `alarm_if` G27 to G30 in a canned cycle | B-64697EN/01 p.412 |
| FANUC-0IF-MC-08 | PS0037 `alarm_if` plane change under G41/G42 | B-64697EN/01 p.411 |
| FANUC-0IF-MC-09 | PS0034 `alarm_if` compensation start or cancel in G02/G03 | B-64697EN/01 p.411 |
| FANUC-0IF-MC-10 | PS0004, PS0005 `alarm_if` word format | B-64697EN/01 p.410 |
| HAAS-NGC-MILL-01 | X, Y, Z `needs_decimal_point` | Mill-ProgrammingWorkbook-2015 p.34 |
| HAAS-NGC-MILL-02 | program format: at most one M code per block | 96-8210-RevV-2025-12 p.236 |
| HAAS-NGC-MILL-03 | program format: several G codes only from different groups | 96-8210-RevV-2025-12 p.236 |
| HAAS-NGC-MILL-04 | G01 `requires_word` F | 96-8210-RevV-2025-12 p.238 |
| HAAS-NGC-MILL-05 | G43, G44 `requires_word` H (and H0 facts above) | 96-8210-RevV-2025-12 p.380 |
| HAAS-NGC-MILL-06 | G41 `requires_word` D | 96-8210-RevV-2025-12 p.249 |
| HAAS-NGC-MILL-07 | G02 `conflicts_with` I/J/K and R in one block | Mill-ProgrammingWorkbook-2015 p.41 |
| HAAS-NGC-MILL-08 | G02, G03 `conflicts_with` R for a full 360-degree arc | Mill-ProgrammingWorkbook-2015 p.76 |
| HAAS-NGC-MILL-09 | G81 `requires_word` Z (other cycles above) | 96-8210-RevV-2025-12 p.409 |
| HAAS-NGC-MILL-10 | M06 `same_block`: T in this or an earlier block | Mill-ProgrammingWorkbook-2015 p.125 |

## Result on CamCraft v0.34.0 (`bd18d80c2221`, 2026-12-30)

The support page shows these results ([`data/support/software-checks.toml`](../data/support/software-checks.toml), CamCraftLabs#1615). 427 programs were found and 233 linted: 0 errors, 0 warnings. The lane ends with exit status 3, because 30 of the linted programs have blocks that no rule reads.

| Post | Rule set | Programs | Findings | Programs with blocks that are not read |
|---|---|---|---|---|
| Fanuc | `fanuc-0if-mc` | 44 | 0 | 5 |
| Haas | `haas-ngc-mill` | 23 | 0 | 1 |
| Siemens 840D | `sinumerik-840d` | 20 | 0 | 1 |
| Siemens 810M | `sinumerik-810m` | 14 | 0 | 14 |
| Heidenhain | `heidenhain-tnc640` | 15 | 0 | 0 |
| Tormach PathPilot | `tormach-pathpilot` | 47 | 0 | 9 |
| grblHAL | `grblhal` | 15 | 0 | 0 |
| TinyG | `tinyg` | 13 | 0 | 0 |
| LinuxCNC | `linuxcnc` | 13 | 0 | 0 |
| Grbl 1.1 | `grbl` | 14 | 0 | 0 |
| Mach4 | `mach4` | 14 | 0 | 0 |
| Grbl 1.1 Laser | `grbl` | 1 | 0 | 0 |

In the 810M programs these are the program head `%MPF1` in all 14, and the R-parameter lines, which give a cycle its values, in the 4 with drilling or tapping cycles (`drill_peck`, `drill_plate`, `tap_plate`, `synth_sinumerik-810m`). In the others they are the macro statements of the probing programs. The other 194 programs are of posts that have no rule set (177) or are in no family of `lane/families.toml` (17: Centroid CNC12 Mill and Brother HS Wire EDM). No seeded faults were used in this run.

## Historical pilot lane result on CamCraft `main` (`2c189627b`, 2026-12-06)

| Item | Value |
|---|---|
| Programs found | 398 (`*.nc`, `*.ISO`, `*.SBL`, `*.SBR` under the two roots) |
| Linted | 167 in total. Of these, 118 are 42 with `fanuc-0if-mc`, 22 with `haas-ngc-mill`, 41 with `tormach-pathpilot`, 13 with `linuxcnc`; 14 more are with `mach4` and 20 with `sinumerik` (CamCraftLabs#9), and the others are with `grbl`. The Fanuc and Haas 64 are the pilot's 58 plus 6 new goldens: `inverted/`, `pattern_folder/`, `program_entry/`. The Tormach and LinuxCNC 54 were added with CamCraftLabs#9. |
| Findings | 0 errors, 0 warnings |
| Not linted at that run | 231, in 10 families: Doosan, Mazak, Sinumerik 810M, Heidenhain, Mach3, Grbl and kin, lathe, plasma, EDM, and other synthetic goldens. CamCraftLabs#125 later added generated sets for several of these control families. |
| Not mapped | 0 |
| Seeded faults at that run | 95 of 95 caught, each on a real golden: 20 for Fanuc and Haas, one per rule; 48 for Tormach and LinuxCNC, one per `error` rule plus 4 same-block cases; 9 for Mach4 (one per `error` rule); 8 for Sinumerik (one per `error` rule); the other 10 for Grbl |
| Lane run time at that run | 0.2 s wall time for the whole lane with the seeded faults (release build, Apple-silicon laptop, including the `cargo run` start) |

### Read-back (non-blocking)

- **Inputs.** LinuxCNC `rs274` 2.9.4 (`linuxcnc-uspace 1:2.9.4-2+deb13u1`) in a throwaway `debian:trixie` container on an idle colima VM, reached by ssh. 56 programs: the lint families without probing and 5-axis, the two `arc_planes` goldens left out (see below), and the three Tormach/LinuxCNC baselines.
- **Moves.** 32,988 of 32,989 commanded moves were matched.
- **Issues.** 2 noise issues, both from the `haas-g83-dwell-p` entry on `synth_haas.nc:38` (the interpreter error and its follow-on missing move). 0 unexplained.
- **How it was run.** Locally, the script's steps were replayed over ssh, as in the pilot. The script itself runs end to end in the workflow's `readback` job on the GitHub runner, with the local docker (`-`).

**The pilot's open item is now closed.** CamCraft's golden test writes the line `(synthetic program, posted for syntax conformance)` before `%` in `arc_planes.nc` (helper `with_synthetic_marker` in `crates/app/tests/common/mod.rs`). The post does not write it, so it is not a post bug. rs274 stops on it. A noise entry for that error would also hide a post that really writes text before `%`. So the two `arc_planes` goldens are left out of the read-back, and lint still checks them.

## Grbl family (CamCraftLabs#26)

`rules/generated/grbl.toml` (10 rules, from `data/ncfacts/grbl.jsonl`) lints the `grbl`, `grbl-laser` and `synth_grbl` programs. Families with `grbl_sim = true` in `lane/families.toml` are meant for a Grbl simulator read-back (`lane/grbl-readback.sh`, `nc-lint readback --grbl-blocks`). That read-back is **experimental and not in the nightly workflow**: the simulator's response stream was not reliable (see [decision 26](decisions/26-grbl-readback.md)). `rules/generated/grblhal.toml` (13 rules) lints the `grblhal` programs and `rules/generated/tinyg.toml` (8 rules, from `data/ncfacts/tinyg.jsonl`; [decision](decisions/26-tinyg-rules.md)) lints the `tinyg` programs. FluidNC and Carvera programs have no rule set yet.

## Fold-in to CamCraft

In CamCraft the lane becomes a `cargo test`, with no CLI, no workflow and no Python:

- Move `lane.rs`, `lane_report.rs` and `glob.rs` together with the nc-lint crate, as a test-only crate (CamCraftLabs#10 renames it to `camcraft-nclint`).
- Move the generated rule data, its specs and `lane/families.toml` with it. If CamCraftLabs#10 moves the rule data to JSON, the family and generated rule files can follow; the family table is read in one place (`Families::from_toml`).
- The test passes the workspace root as the checkout. It calls `lane::run` over the generated rule sets and asserts `!lane.failed()`. On failure it prints `lane_report::render` (or writes it under `target/`).
- The family table then lives next to the posts. A new post directory shows up as "not mapped", so the PR that adds a post also adds its family entry.
- The rs274 read-back does not go into `cargo test`: it needs docker and a GPL tool. It stays a scheduled, non-blocking CI job in CamCraft, as recommended in the pilot report.
