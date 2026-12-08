# nc-lint feasibility pilot: report for CamCraft #5884

Pilot for [NeoTech/Camcraft#5884](https://github.com/NeoTech/Camcraft/issues/5884): check posted programs against control-manual facts and against an independent interpreter, not only against our own reader. Two controls (FANUC 0i-F mill and Haas NGC mill), 20 verified facts, LinuxCNC `rs274` as the independent reader.

## Short answer

- **Lint (manual facts as rules):** 0 findings on 58 Fanuc/Haas programs (30,810 lines), so 0 false positives. On 8 seeded faults it caught 7. It runs in-process, about 7 ms per file. **It is worth a gate lane now.**
- **Read-back (rs274):** 39,908 of 39,909 commanded moves match rs274 in end point, feed, arc centre and direction, in all three planes and in inch. Of rs274's 129 complaints, 127 are dialect noise in 5 known groups and 2 are one open item (below). It caught 4 of the 8 seeded faults, among them the only fault that lint cannot see (a wrong arc centre). It needs docker and a GPL tool, so it should start as a **non-blocking lane**, compared against the CL toolpath and not against the NC text.
- **Real CamCraft bugs found: none.** One open item (a text line before `%` in the `arc_planes` goldens) is most likely written by the golden test, not by the post. It is listed below with its evidence and is not filed.

## Setup

| Item | Value |
|---|---|
| CamCraft input | fresh sparse clone of `NeoTech/Camcraft` at `2102d7b` (`examples/catalog`, `crates/app/tests/golden/nc`), read only |
| Programs | 11 catalog mill programs (default Fanuc post), 27 Fanuc goldens (default post, `fanuc/`, `inch/fanuc/`, `synth_fanuc`), 20 Haas goldens (`haas/`, `inch/haas/`, `synth_haas`), and 3 LinuxCNC-dialect programs (Tormach catalog `wrapped`, `synth_tormach`, `synth_linuxcnc`) as a read-back baseline. The list is in [`pilot/targets.tsv`](../pilot/targets.tsv). Lathe and EDM catalog cases are out of scope (mill rules only). |
| Rules | [`rules/fanuc-0if-mc.toml`](../rules/fanuc-0if-mc.toml), [`rules/haas-ngc-mill.toml`](../rules/haas-ngc-mill.toml): 10 rules each |
| Independent reader | LinuxCNC `rs274` 2.9.4 (`linuxcnc-uspace 1:2.9.4-2+deb13u1`, arm64) in a throwaway `debian:trixie` container on an idle colima VM, reached by ssh. Nothing was installed on any host. The container was removed after the run. |
| Tool | `crates/nc-lint`: a library and a CLI (`nc-lint lint`, `nc-lint readback`), with its own small tokenizer. The `gcode` crate was not used because it gives `f32` values and drops the decimal point, which the decimal-point rules need. New dependencies: `serde` and `toml`, to read the rules as data. |

### The 20 rules

Each rule is one fact that the knowledge graph marks verified, restated in our own words, with the manual and the page. Two of the cited pages (PS0045; the Haas block-format page 236) were also read against the rule text. Unverified facts were not used.

| Id | Check | Source |
|---|---|---|
| FANUC-0IF-MC-01 | X/Y whole values need a decimal point | D74F-0210-PB11-02.1-2018 p.98 |
| FANUC-0IF-MC-02 | O number 1 to 9999 (PS0074) | B-64697EN/01 p.414 |
| FANUC-0IF-MC-03 | G01 needs an active F | D74F-0210-PB11-02.1-2018 p.99 |
| FANUC-0IF-MC-04 | F0 not allowed (PS0011) | B-64697EN/01 p.410 |
| FANUC-0IF-MC-05 | G02/G03 needs R or I/J/K (PS0022) | B-64697EN/01 p.411 |
| FANUC-0IF-MC-06 | G73/G83 need a non-zero Q (PS0045) | B-64697EN/01 p.412 |
| FANUC-0IF-MC-07 | no G27 to G30 inside a canned cycle (PS0044) | B-64697EN/01 p.412 |
| FANUC-0IF-MC-08 | no plane change while G41/G42 (PS0037) | B-64697EN/01 p.411 |
| FANUC-0IF-MC-09 | G40/G41/G42 not in G02/G03 mode (PS0034) | B-64697EN/01 p.411 |
| FANUC-0IF-MC-10 | word format: number after address, one decimal point (PS0004/5) | B-64697EN/01 p.410 |
| HAAS-NGC-MILL-01 | X/Y/Z whole values need a decimal point | Mill-ProgrammingWorkbook-2015 p.34 |
| HAAS-NGC-MILL-02 | one M code per block | 96-8210-RevV-2025-12 p.236 |
| HAAS-NGC-MILL-03 | no two G codes of one modal group in a block | 96-8210-RevV-2025-12 p.236 |
| HAAS-NGC-MILL-04 | G01 needs F | 96-8210-RevV-2025-12 p.238 |
| HAAS-NGC-MILL-05 | G43/G44 need a non-zero H | 96-8210-RevV-2025-12 p.380 |
| HAAS-NGC-MILL-06 | G41/G42 need D | 96-8210-RevV-2025-12 p.249 |
| HAAS-NGC-MILL-07 | arc with both R and I/J/K | Mill-ProgrammingWorkbook-2015 p.41 |
| HAAS-NGC-MILL-08 | full circle with R | Mill-ProgrammingWorkbook-2015 p.76 |
| HAAS-NGC-MILL-09 | canned cycle needs Z in its block | 96-8210-RevV-2025-12 p.409 |
| HAAS-NGC-MILL-10 | M06 needs T in this or an earlier block | Mill-ProgrammingWorkbook-2015 p.125 |

Rules are TOML data. The engine has 9 generic check kinds (`decimal_point`, `requires_word`, `words_together`, `word_range`, `max_per_block`, `same_group`, `forbidden_while`, `full_circle_r`, `word_format`). All 20 rules use these kinds and no rule needed new code.

## Findings per file

Lint = number of rule findings. Read-back = commanded moves matched by an rs274 move (end point within 0.001, same kind), then the count of rs274 issues explained as noise, then the count left unexplained. Raw output: [`pilot/results/lint.txt`](../pilot/results/lint.txt) (one header line, `0 findings on 58 files`: nc-lint prints nothing for a clean file), [`pilot/results/readback.txt`](../pilot/results/readback.txt).

| File | Rules | Lint | Moves matched | Noise | Unexplained |
|---|---|---|---|---|---|
| catalog/2d/adaptive-pocket | fanuc | 0 | 13316 / 13316 | 0 | 0 |
| catalog/2d/contour-tabs | fanuc | 0 | 106 / 106 | 0 | 0 |
| catalog/2d/edge-work | fanuc | 0 | 34 / 34 | 0 | 0 |
| catalog/2d/first-part | fanuc | 0 | 296 / 296 | 0 | 0 |
| catalog/2d/hole-work | fanuc | 0 | 235 / 235 | 0 | 0 |
| catalog/2d/slots | fanuc | 0 | 834 / 834 | 0 | 0 |
| catalog/3d/rest | fanuc | 0 | 2366 / 2366 | 0 | 0 |
| catalog/3d/rough-finish | fanuc | 0 | 3289 / 3289 | 0 | 0 |
| catalog/probing/probe-face | fanuc | 0 | 41 / 41 | 10 | 0 |
| catalog/multiaxis/five-axis | fanuc | 0 | 3513 / 3513 | 3 | 0 |
| catalog/multiaxis/indexed | fanuc | 0 | 3599 / 3599 | 3 | 0 |
| catalog/multiaxis/wrapped (Tormach) | baseline | – | 10574 / 10574 | 0 | 0 |
| golden/arc_planes | fanuc | 0 | 10 / 10 | 0 | **1** |
| golden/contour_control_comp | fanuc | 0 | 22 / 22 | 0 | 0 |
| golden/contour_disc_hole | fanuc | 0 | 47 / 47 | 0 | 0 |
| golden/contour_plate_with_hole | fanuc | 0 | 51 / 51 | 0 | 0 |
| golden/contour_tangential_lead | fanuc | 0 | 47 / 47 | 0 | 0 |
| golden/contour_wear_comp | fanuc | 0 | 30 / 30 | 0 | 0 |
| golden/drill_peck | fanuc | 0 | 5 / 5 | 0 | 0 |
| golden/drill_plate | fanuc | 0 | 9 / 9 | 0 | 0 |
| golden/face_square_40x40 | fanuc | 0 | 13 / 13 | 0 | 0 |
| golden/face_square_40x40_stepped | fanuc | 0 | 37 / 37 | 0 | 0 |
| golden/multiaxis_deburr_tilthead | fanuc | 0 | 45 / 45 | 1 | 0 |
| golden/pocket_waterline_plate_with_island | fanuc | 0 | 39 / 39 | 0 | 0 |
| golden/pocket_zigzag_plate_with_island | fanuc | 0 | 265 / 265 | 0 | 0 |
| golden/slot_fullwidth_centerline | fanuc | 0 | 11 / 11 | 0 | 0 |
| golden/slot_wide_channel_rows | fanuc | 0 | 26 / 26 | 0 | 0 |
| golden/tap_plate | fanuc | 0 | 5 / 5 | 0 | 0 |
| golden/thread_mill_external_m8_multi_form | fanuc | 0 | 36 / 36 | 0 | 0 |
| golden/thread_mill_m8_multi_form | fanuc | 0 | 25 / 25 | 0 | 0 |
| golden/trace_plate_with_hole | fanuc | 0 | 33 / 33 | 0 | 0 |
| golden/trochoid_slot_small | fanuc | 0 | 80 / 80 | 0 | 0 |
| golden/synth_fanuc | fanuc | 0 | 25 / 25 | 0 | 0 |
| golden/fanuc/probe_bore_centre | fanuc | 0 | 2 / 2 | 26 | 0 |
| golden/fanuc/probe_corner | fanuc | 0 | 3 / 3 | 22 | 0 |
| golden/fanuc/probe_corner_negative | fanuc | 0 | 3 / 3 | 22 | 0 |
| golden/fanuc/probe_edge_negative_x | fanuc | 0 | 2 / 2 | 12 | 0 |
| golden/inch/fanuc/contour_plate_with_hole | fanuc | 0 | 51 / 51 | 0 | 0 |
| golden/inch/fanuc/drill_peck | fanuc | 0 | 5 / 5 | 0 | 0 |
| golden/synth_haas | haas | 0 | 24 / 25 | 2 | 0 |
| golden/haas/arc_planes | haas | 0 | 10 / 10 | 0 | **1** |
| golden/haas/contour_control_comp | haas | 0 | 22 / 22 | 0 | 0 |
| golden/haas/contour_disc_hole | haas | 0 | 47 / 47 | 0 | 0 |
| golden/haas/contour_plate_with_hole | haas | 0 | 51 / 51 | 0 | 0 |
| golden/haas/contour_tangential_lead | haas | 0 | 47 / 47 | 0 | 0 |
| golden/haas/contour_wear_comp | haas | 0 | 30 / 30 | 0 | 0 |
| golden/haas/drill_peck | haas | 0 | 5 / 5 | 0 | 0 |
| golden/haas/drill_plate | haas | 0 | 9 / 9 | 0 | 0 |
| golden/haas/face_square_40x40 | haas | 0 | 13 / 13 | 0 | 0 |
| golden/haas/face_square_40x40_stepped | haas | 0 | 37 / 37 | 0 | 0 |
| golden/haas/pocket_waterline_plate_with_island | haas | 0 | 39 / 39 | 0 | 0 |
| golden/haas/pocket_zigzag_plate_with_island | haas | 0 | 265 / 265 | 0 | 0 |
| golden/haas/probe_bore_centre | haas | 0 | 2 / 2 | 26 | 0 |
| golden/haas/slot_fullwidth_centerline | haas | 0 | 11 / 11 | 0 | 0 |
| golden/haas/slot_wide_channel_rows | haas | 0 | 26 / 26 | 0 | 0 |
| golden/haas/tap_plate | haas | 0 | 5 / 5 | 0 | 0 |
| golden/haas/trace_plate_with_hole | haas | 0 | 33 / 33 | 0 | 0 |
| golden/inch/haas/contour_plate_with_hole | haas | 0 | 51 / 51 | 0 | 0 |
| golden/inch/haas/drill_peck | haas | 0 | 5 / 5 | 0 | 0 |
| golden/synth_tormach | baseline | – | 25 / 25 | 0 | 0 |
| golden/synth_linuxcnc | baseline | – | 21 / 21 | 0 | 0 |
| **Total (61 files)** | | **0** | **39908 / 39909** | **127** | **2** |

The one unmatched move (`synth_haas.nc:38`) is the G83 block that rs274 rejects (Haas `P` dwell, noise group 5). The tool counts it as a follow-on of that error.

### Classification

| Class | Lint | Read-back |
|---|---|---|
| Real issue in CamCraft output | 0 | 0 |
| Dialect noise (control and interpreter differ) | 0 | 127 |
| Harness noise (our setup; removed before the final run) | 0 | 92 in earlier runs, 0 in the final run |
| Rule error (rule or reader wrong) | 0 | 0 |
| Open, needs triage | 0 | 2 (one cause) |

**Dialect noise groups** ([`pilot/rs274-noise.toml`](../pilot/rs274-noise.toml)):

| Group | Count | Where |
|---|---|---|
| 1. `G31` skip probing (LinuxCNC probes with G38.x) | 49 | probing programs |
| 2. Macro B `IF [..] THEN` (LinuxCNC uses O-word `if`) | 59 | probing programs |
| 3. Macro B bare expressions `#1=#2+3` (LinuxCNC needs brackets) | 10 | probing programs |
| 4. `G43.4` tool centre point (not in LinuxCNC 2.9) | 7 | 5-axis programs |
| 5. Haas `G83 ... P` dwell (LinuxCNC rejects `P` on G83) | 2 | synth_haas (error and its follow-on move) |

Nearly all noise (125 of 127) is in two feature areas: probing with macros, and 5-axis TCP. The other 2 are the Haas `G83 P` dwell.

**Harness noise in earlier runs:** 28 "tool not found" errors with rs274's default tool table, and then 64 "cutter compensation entry move/arc not greater than tool radius" errors with a tool table of diameter 10. These programs use wear/control compensation, where D holds a small wear value. A tool table T1 to T30 with D0 removed both groups. A lane must fix the tool table this way.

### Open item: text before `%` (2 files, not filed)

- Evidence: `crates/app/tests/golden/nc/arc_planes.nc` and `.../haas/arc_planes.nc` start with `(synthetic program, posted for syntax conformance)`, and `%` comes on line 2. rs274 stops on it: `Bad character '%' used`. Haas has a verified fact that `%` marks the start of a program (96-8210-RevV-2025-12 p.236), so a line before it is outside the program.
- Why it is probably not a post bug: the same header is in the `arc_planes` golden of every post (mazak, sinumerik, heidenhain, ...), and no program that the posts write for the catalog has it. It looks like a header that the golden test adds to a synthetic toolpath.
- To close it: check where the golden test writes that line. If the post never writes text before `%`, nothing is needed. Otherwise a Haas rule "first line is `%`" would be a one-line addition.

### Other observations

- If a program does not state G98/G99, rs274 retracts canned cycles to the R plane, while FANUC 0i-F powers on in G98 (verified fact, D74F p.179). CamCraft's posts write `G99` before each cycle, so this does not affect CamCraft today. It is a trap for any future read-back that tracks the retract height.
- rs274 checks that an arc's start and end radius agree. That is the one check lint cannot do, and it found the seeded arc-centre error (below).

## Seeded faults (sensitivity)

Every rule passed and every move matched, so a clean result says nothing on its own. To show what each check can see, 8 known faults were put into copies of real programs ([`pilot/seeded-faults.py`](../pilot/seeded-faults.py), output [`pilot/results/seeded-faults.txt`](../pilot/results/seeded-faults.txt)):

| Fault | Lint | Read-back |
|---|---|---|
| arc centre off by 0.5 mm (Haas) | – | yes: "Radius to end of arc differs from radius to start" |
| `X55` without decimal point (Fanuc) | yes FANUC-0IF-MC-01 | – (LinuxCNC reads 55) |
| G73 without Q (Fanuc) | yes FANUC-0IF-MC-06 | yes |
| two M codes in a block (Haas) | yes HAAS-NGC-MILL-02 | – |
| `G43 H0` (Haas) | yes HAAS-NGC-MILL-05 | – |
| arc with R and I/J (Haas) | yes HAAS-NGC-MILL-07 | yes |
| G28 inside a canned cycle (Fanuc) | yes FANUC-0IF-MC-07 | – |
| first G01 without F (Fanuc) | yes FANUC-0IF-MC-03 | yes |
| **Caught** | **7 / 8** | **4 / 8** |

The two checks complement each other. Together they caught 8 of 8, and neither raised a false alarm on the faulted files.

## False-positive rate

- Lint: 0 findings on 58 programs (30,810 lines): **0 false positives**. On the seeded faults every finding was a true hit.
- Read-back, without a noise list: 129 issues on 61 files, of which 0 were real. With the noise list (5 entries), 2 issues were left, from one open item. On the 49 Fanuc/Haas programs with no probing and no 5-axis, the raw read-back gave 4 issues in 3 files (2 Haas `G83 P`, 2 `arc_planes` header), and 46 files gave none. On the 3 LinuxCNC-dialect baselines it gave none.

## Run time

Measured on an Apple-silicon laptop (nc-lint, release build) and an idle arm64 colima VM (rs274):

| Step | Time |
|---|---|
| `nc-lint lint`, 58 files (one process per file) | 432 ms in total, about 7 ms per file |
| rs274, 61 files (about 40,000 moves) | 555 ms in total; largest file 53 ms (13,342 lines) |
| `nc-lint readback`, 61 files | 214 ms in total |
| Cold container setup (`apt-get install linuxcnc-uspace`, image cached) | 68 s |

As an in-process `cargo test` over the goldens, lint would cost well under one second. Read-back cost is almost all container setup. A prebuilt image would cut it to a few seconds.

## Cost per added control

| Work | Cost |
|---|---|
| Lint rules for a word-address (ISO/Fanuc-like) control: Mazak EIA, Okuma OSP-EIA, Doosan, Mach, Fanuc lathe | Data only, about 1 to 2 hours: query `kg -c <control> --verified` by predicate (`requires_word`, `alarm_if`, `limit`, `same_block`, `conflicts_with`, `needs_decimal_point`), pick the checkable facts, write 10 to 20 TOML rules, and add one seeded-fault test per rule. The 9 check kinds covered all 20 rules here. |
| A control with another syntax (Heidenhain conversational, Sinumerik high-level) | A new tokenizer and probably 2 to 4 new check kinds: about 1 to 3 days. |
| Lathe rules | New state (diameter mode, G96/G97, G71-style cycles): about 1 day. |
| Read-back for a new control that rs274 can read (Tormach, LinuxCNC, Mach-like, other Fanuc-like) | Add the files and run once, then sort the new errors into noise entries: about 30 minutes. |
| Read-back for a control rs274 cannot read (Heidenhain, Siemens, Mazatrol) | Not feasible with rs274. It would need another reader, or CL comparison only. |

The bottleneck is fact verification. FANUC 0i-F has only 49% of its facts verified in the graph (808 of 1,642). Haas NGC and classic are 100% verified.

## Limits of this pilot

- The read-back compares rs274 with a literal reading of the NC text by nc-lint's own small RS-274 state machine. That state machine makes the same Fanuc assumptions as the posts (I/J/K incremental, G90 by default). So the comparison shows that the Fanuc/Haas output reads the same way in the LinuxCNC dialect. It does not show that the moves are what CamCraft meant. For that, compare rs274 with the CL toolpath (`crates/app/tests/golden/*.cl` exists for many goldens).
- Lint does not evaluate Macro B (`#`, `IF`, `WHILE`). It skips those blocks.
- Position tracking is lost after G28/G30/G53/G92 and work-offset changes, and Z is lost after a canned cycle. The next block that states those axes sets them again.
- Only mill rules, two controls, verified facts only. No rule was given warning severity.
- `pilot/rs274-readback.sh` was first replayed step by step over ssh. In the review fix round it was run once end to end as committed, on the docker host itself (`-` host, local docker): exit 0, 70 s wall time, and its rs274 output is identical to the step-by-step run's (82,517 lines before `=== TIMING`, `linuxcnc-uspace 1:2.9.4-2+deb13u1`). `run-pilot.py` on that output gives the committed `lint.txt` and `readback.txt` unchanged.

## Recommendation for #5884

1. **Worth a gate lane: yes, lint first.** Move `nc-lint` (tokenizer, state, rules, check: about 1,000 lines with unit tests; deps `serde` and `toml`) into CamCraft as a test-only crate. Add a `cargo test` that lints every golden and catalog program with the rule set of its post's control. It is fast, it has no GPL or docker, it measured 0 false positives, and it catches the dialect faults our own reader would accept. Fail only on `error` rules.
2. **Rule for how a fact becomes a failing rule:** (a) the fact is `verified` in the knowledge graph, (b) a check kind expresses it, (c) it has a seeded-fault test that fires, and (d) it gives 0 findings on the full golden and catalog corpus, or each finding is triaged as a real bug. Otherwise the rule is a `warning`. An unverified fact can only ever be a warning.
3. **Read-back second, as a non-blocking (scheduled or label-triggered) lane** for Fanuc-like, Haas, LinuxCNC and Tormach posts: a prebuilt rs274 image, a D0 tool table, and the noise list as reviewed data. Compare against the CL toolpath within the path tolerance, not against the NC text. Exclude probing programs and 5-axis TCP programs, or keep them warning-only, because all the noise is there. Make it blocking only after a few weeks with 0 unexplained issues.
4. Sub-issues to file once this is accepted: (a) rule set and check kinds, as data, per control; (b) lint lane in `cargo test`; (c) rs274 read-back against CL with the noise list; (d) the `arc_planes` `%` header triage.

## Reproduce

```sh
# 1. the rs274 run (needs a docker host reachable by ssh; `-` for the local docker)
pilot/rs274-readback.sh <ssh-host> 2102d7b > rs274-output.txt
# 2. lint and read-back over all targets (needs a CamCraft checkout at 2102d7b)
cargo build --release
python3 -I pilot/run-pilot.py <camcraft-checkout> rs274-output.txt
# 3. seeded faults (needs a running container with rs274)
python3 -I pilot/seeded-faults.py <camcraft-checkout> <ssh-host> <container>
```

## Added controls: Tormach PathPilot and LinuxCNC (CamCraftLabs#9)

Follow-up on CamCraftLabs#9: the first two controls after the pilot, mill only. Decisions: [`docs/decisions/9-nc-lint-pathpilot-linuxcnc.md`](decisions/9-nc-lint-pathpilot-linuxcnc.md).

### Short answer

- **Lint:** 0 findings on 70 programs (54 from the `tormach` post, 16 from the `linuxcnc` post; 17,402 lines). So there are 0 false positives and nothing to triage. 48 seeded faults, one per rule, gave 48 hits.
- **Read-back (rs274):** 15,321 of 15,321 commanded moves match. 2 interpreter errors, both dialect noise (PathPilot M207/M210). There were 0 unexplained issues. As the issue expected, PathPilot gives almost no dialect noise.
- **Real CamCraft bugs found: none.**
- **The manuals and rs274 disagree on 4 of the 48 facts.** rs274 2.9.4 runs a bare `G0`, G53 with cutter compensation on (in both rule sets), and M6 with no earlier T, without an error. Those 4 rules are `warning`, and the other 44 are `error`.

### Setup

| Item | Value |
|---|---|
| CamCraft input | fresh blobless clone of `NeoTech/Camcraft` at `2c189627b`, read only |
| Programs | [`pilot/controls/targets.tsv`](../pilot/controls/targets.tsv): `crates/app/tests/golden/nc/tormach/` (incl. `explain_*`, probing, 4th axis, TSC), `inch/tormach/`, `synth_tormach`, the `tormach` files of `crates/post/tests/golden/` and `recorded/golden/`, the catalog `wrapped` (Tormach post, G93 with A), the micro-arc tester kit; `crates/app/tests/golden/nc/linuxcnc/`, `synth_linuxcnc`, the `linuxcnc` post goldens. Lathe and plasma (`tormach-lathe`, `tormach-plasma`) are out of scope. |
| Rules | [`rules/tormach-pathpilot.toml`](../rules/tormach-pathpilot.toml) (22 rules, Tormach mill programming KB `KB-1100MX-Programming`), [`rules/linuxcnc.toml`](../rules/linuxcnc.toml) (26 rules, LinuxCNC 2.9.7 docs, ch. 11, one from ch. 9) |
| Facts | Verified facts, spot-checked against `data/ncfacts` (CamCraftLabs#2). A full cross-check is a follow-up. The LinuxCNC pages behind the new check kinds were read in the page text. There is no page text for the Tormach documents. |
| Independent reader | LinuxCNC `rs274` 2.9.4 (`linuxcnc-uspace 1:2.9.4-2+deb13u1`, arm64) in a throwaway `debian:trixie` container on a colima VM, by ssh. Nothing was installed on a host. The run replayed `pilot/rs274-readback.sh` step by step over ssh: the same commands, the T1-T1000 tool table and the target list. |

### Engine additions

32 of the 48 rules fit the 9 pilot check kinds. The other 16 needed small, data-driven additions:

- `requires_word.positive`, for Q > 0 on G73/G83.
- `requires_word.state = "inverse_time"`, for "F on every feed block in G93".
- `forbidden_while` with `inverse_time`, for "no canned cycle in G93".
- An optional `word_range.max`, for the lower limits on H, S and T.
- `axis_after_cancel`, for axis words after G80, with the exempt codes in the rule data.
- `program_end`, for M2/M30 or `%` wrapping.

The reader also learnt G38.2 to G38.5 as probe moves, as G31 already was, and G41.1/G42.1 as cutter compensation. With these changes the pilot's own Fanuc/Haas run at `2102d7b` gives byte-identical `lint.txt` and `readback.txt`.

### Read-back triage

| Class | Count | Detail |
|---|---|---|
| Real issue in CamCraft output | 0 | |
| Dialect noise | 2 | `tsc_1500mx_face`: PathPilot M207/M210 (through-spindle coolant on/off, ncfacts TC-Supported-M-Codes-Reference p1). Stock LinuxCNC rejects M codes above 199. They have two exact entries in [`pilot/rs274-noise.toml`](../pilot/rs274-noise.toml). |
| Harness noise (fixed before the final run) | 14 + 113 | 14 "Requested tool N not found" errors (the probe T99 and T255; the table was T1-T30, now T1-T1000). 113 missing moves in 8 probing files: nc-lint read G38.x as rapids, and now reads them as probe moves. |
| Open | 0 | |

Probe moves are not compared, the same as G31 in the pilot. Moves that follow a probe in incremental mode are not compared either: the standalone rs274 makes up its own trip point. So in the probing programs the read-back checks only the moves before the first probe and the moves after the next absolute position.

### Seeded faults

[`pilot/controls/seeded-faults.py`](../pilot/controls/seeded-faults.py) puts one fault per rule into a real golden and runs nc-lint and rs274 on it. The output is in [`pilot/controls/results/seeded-faults.txt`](../pilot/controls/results/seeded-faults.txt). The same 48 faults, on one small program, are also a `cargo test` (`crates/nc-lint/tests/controls.rs`), which fails if a rule has no fault.

| | Lint | rs274 error |
|---|---|---|
| Tormach PathPilot (22) | 22 | 20 |
| LinuxCNC (26) | 26 | 24 |
| **Total (48)** | **48** | **44** |

- **rs274 gives no error (4):** `TORMACH-PP-02` (bare `G0`), `TORMACH-PP-09` and `LINUXCNC-11` (G53 with cutter compensation on; LinuxCNC page 954 lists it as an error), and `LINUXCNC-26` (M6 with no earlier T). These rules are `warning`. The manuals state the facts, and the facts are verified, but the interpreter that PathPilot and LinuxCNC share accepts the code. A gate should not fail on them until a machine run settles the question.
- **rs274 errors for another reason (3):** cycle in G93 (`-14` of both sets) gives "Cannot feed with zero feed rate", not a G93 message. `TORMACH-PP-22` (T1001) gives "tool not found" only because the table ends at T1000. Lint is the only direct check of these 3.
- rs274 does not stop at the end of a file without M2/M30. It repeats the error and never ends, so the script gives it 20 s and caps its output.

### Cost per control (measured)

| Control | Rules | Programs | Agent time | False positives |
|---|---|---|---|---|
| Tormach PathPilot | 22 (2 warning) | 54 | about 40 min, with the shared engine work and the rs274 triage | 0 |
| LinuxCNC | 26 (2 warning) | 16 | about 20 min (it reused the PathPilot work) | 0 |
| Mach4 | 10 (1 warning) | 14 (13 goldens and `synth_mach4`) | about 30 min, with one new check kind | 0 |
| Heidenhain TNC ISO | 9 | 15 (14 goldens and `synth_heidenhain`) | about 2 h, with the new tokenizer and two check kinds | 0 |
| Siemens Sinumerik 810M | 13 | 14 (13 goldens and `synth_sinumerik-810m`) | about 1 h | 0 |

These times are wall time of one agent session, and they are estimates, not exact measures. Most of the time went into choosing facts that a check kind can express, and into rs274 triage. The engine additions took about 15 minutes. Run time: lint is 322 ms for 70 files, one process per file. rs274 is 607 ms in total (largest file 48 ms), and nc-lint read-back is 259 ms.

### Left on CamCraftLabs#9

Nothing is left of the "Done means": PathPilot, LinuxCNC, Mach4 and Sinumerik 840D sl / 828D were done before, Heidenhain TNC ISO and Sinumerik 810M are done now (see "Heidenhain TNC ISO" and "Siemens Sinumerik 810M" below), and the GRBL family read-back is done under CamCraftLabs#26. The Klartext post of CamCraft writes no golden under the lane roots, so a Klartext rule set is dropped on record (docs/decisions/9-nc-lint-heidenhain-iso-810m.md).

### Mach4

`rules/mach4.toml`: 10 rules, from the `verified` Mach4 facts that a check can express (dwell, G54.1, G65/G66, M98 and M62-M65 words, R with I/J/K, G93 feed, one M per block, G11 alone). Nine are `error` and have a seeded fault on a real golden in `lane/seeded-faults-controls.toml`; the tenth (G11, the manual says "should") is a `warning` with a Rust seeded-fault test in `crates/nc-lint/tests/mach4.rs`. One new check kind, `only_g_code`. Lane result at CamCraft `7cf7b86ff`: 398 programs, 147 linted, 0 findings, 87 of 87 seeded faults caught.

Facts that were left out, because Mach4 contradicts the usual rule or the check needs state nc-lint does not track: same modal group twice in a block (Mach4 allows it, the last code wins, p10), decimal points (not needed, p10), G80 alone in its block (the CamCraft post writes G80 with other codes, so a warning would be a finding on every golden), G68 only in the XY plane, G87 with G99, and numeric limits on `P` of G54.1 and G10 L20 (`word_range` has no trigger). The Mach4 read-back is open: rs274 reads LinuxCNC's dialect, so it is not used for Mach4.

Facts not checked yet:

- the exit move after G40 (linear, and long enough);
- R below Z in a cycle;
- G41/G42 in the YZ plane;
- a new F after G94/G95.

Each needs state that nc-lint does not track.

### Siemens Sinumerik (840D sl, mill)

`rules/sinumerik-840d.toml`: 9 rules, 8 `error` and 1 `warning` (the D word: machine data can supply one), from `verified` facts of `data/ncfacts/sinumerik-840d.jsonl` (Fundamentals manual and ISO Milling manual): dwell G4 alone and with a duration, pole definitions G110-G112 alone, Q on G73/G83, D and an axis word on G41/G42, no plane change while compensation is on, no G00-G03 with a drilling cycle in one block, and a program end. Each `error` rule has a seeded fault on a real golden in `lane/seeded-faults-sinumerik.toml` and one in `crates/nc-lint/tests/sinumerik.rs`. One engine addition: a rule file may list bare `keywords` (`NORM`, `KONT`, `KONTC`, `KONTT`) that the tokenizer skips. Without it, every block with `G41 NORM` was read as a macro statement and no rule saw it (the first lane run showed this: three seeded faults on such blocks were not caught).

Lane result at CamCraft `6f758108d`: 398 programs, 167 linted (20 with `sinumerik-840d`), 0 findings, 95 of 95 seeded faults caught. Lint only: rs274 does not read this dialect, and no independent Sinumerik interpreter that we may run is known. The 20 programs are the `sinumerik/` and `inch/sinumerik/` goldens and `synth_sinumerik.nc`; the 810M post (`sinumerik-810m/`) is another control and has its own rule set since, see "Siemens Sinumerik 810M" below.

Still not read: the control-flow and system-variable lines of the native language (`IF`, `MSG`, `SETAL`, `MEAS=1`, `$AC_...`) are macro statements to nc-lint, and a block with a multi-letter word that is not a listed keyword is skipped. In the probe golden (`probe_bore_centre.nc`), that is every `MEAS=1` move. Facts left out are in [the decision file](decisions/9-nc-lint-sinumerik.md).

Cost: one agent session, estimated at about 3 hours of work for one person to read the facts, choose rules and run the lane (not measured). Most of it went into choosing facts that a check can express and into the keyword addition. False positives on the goldens: 0. One fact was left out on purpose because it would be a finding on the first line of every golden (G40 needs an axis word, see the decision file).

### Heidenhain TNC ISO (mill)

`rules/heidenhain-tnc640.toml`: 9 rules, all `error`, from the `verified` facts of `data/ncfacts/heidenhain-tnc640.jsonl` (HEIDENHAIN TNC 640 User's Manual, ISO Programming, NC Software 34059x-18, ID 892909-2C, for the frame, the end code and the well-formed words; the same manual family's Programming of Machining Cycles, ID 1303406-23, for the cycle facts): the program end M2/M30, the `%` header and `N99999999 %` end-block frame, Q parameters on the G200/G206/G207 cycle blocks, the ranges of Q201, Q206 and Q239, an axis word on M99, the preset number on G247, and well-formed words. Each rule has a seeded fault on a real golden in `lane/seeded-faults-heidenhain.toml` and one in `crates/nc-lint/tests/heidenhain.rs`.

The `heidenhain/**` goldens are the TNC's documented DIN/ISO programming mode, written by CamCraft's `heidenhain` post; they are not Klartext (the issue named Klartext; the evidence is in the [decision file](decisions/9-nc-lint-heidenhain-iso-810m.md)). A new tokenizer, `crates/nc-lint/src/heidenhain.rs`, reads them: it is selected by `dialect = "heidenhain_iso"` in the rule file, treats the `%` header and end block as program markers, `;` and `( )` as comments, the trailing `*` as the block end, and a cycle parameter as a word with its parameter number (`Q200=+2`: parameter 200, value +2). Two new check kinds, `program_frame` and `param_range`, and one extension: `same_group` now also reads M codes, which the 810M set uses. The Klartext post of CamCraft writes no golden under the lane roots, so its rule set is dropped on record.

Lane result at CamCraft `f3702f7f5`: 399 programs, 225 linted (15 with `heidenhain-tnc640`), 0 findings, 138 of 138 seeded faults caught. Lint only: rs274 does not read the Heidenhain dialect, and no independent Heidenhain interpreter that we may run is known. The 15 programs are the `heidenhain/` goldens and `synth_heidenhain.nc`.

### Siemens Sinumerik 810M (mill)

`rules/sinumerik-810m.toml`: 13 rules, all `error`, from the `verified` facts of `data/ncfacts/sinumerik-810m.jsonl` (SINUMERIK 810M/820M Basic Version 3, Part 2: Programming, User Documentation 6ZB5 410-0EQ02-0BA2, 01.93): the dwell G4 alone in its block and with a duration, one code per modal group for the G groups (interpolation, plane, compensation, settable zero offsets, units, cycles, dimensioning, feed modes) and the M groups (program end, spindle), and a program end M02/M30 (M17 ends only an L subroutine, not the program). Each rule has a seeded fault on a real golden in `lane/seeded-faults-sinumerik-810m.toml` and one in `crates/nc-lint/tests/sinumerik810m.rs`.

The 810M dialect is word-address, so the existing tokenizer reads it and the post's R-parameter definition lines (`R05=0 R10=6 ...`) are macro statements no rule reads, as in the 840D set. The only engine change it needed is the `same_group` extension above (M codes).

Lane result at CamCraft `f3702f7f5`: 399 programs, 225 linted (14 with `sinumerik-810m`), 0 findings, 138 of 138 seeded faults caught. Lint only: rs274 does not read the Sinumerik dialect. The 14 programs are the `sinumerik-810m/` goldens and `synth_sinumerik-810m.nc`.

### Reproduce

```sh
pilot/rs274-readback.sh <ssh-host> 2c189627b pilot/controls/targets.tsv > rs274-controls.txt
cargo build --release
python3 -I pilot/run-pilot.py <camcraft-checkout> rs274-controls.txt pilot/controls/targets.tsv pilot/controls/results
python3 -I pilot/controls/seeded-faults.py <camcraft-checkout> <ssh-host> <container>
```
