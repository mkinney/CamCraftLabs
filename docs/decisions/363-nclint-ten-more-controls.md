---
issue: 363
summary: "nc-lint: generated rule sets for Mach3 mill (12 rules), Centroid CNC12 mill (5), Haas NGC lathe (15), Brother SPEEDIO (11), Yasnac LX3 lathe (10), Fanuc 16i/18i-MB (14), Fanuc 21i-MB (8) and Fadal CNC88 (13); LinuxCNC and Mach4 already had sets, so none of the ten is skipped; a rule is a warning where the claim does not say alarm or the check reads less than the control does; no same-group rule for the two Fanuc controls (the last code wins); `nc-lint --list-controls`; one command `sh scripts/nclint-regen.sh` regenerates every set after a new batch"
---

## CamCraftLabs#363 - nc-lint rule sets for ten more controls, and one regenerate command

**Decided.** Of the ten controls the issue names, eight get a new generated rule set and two already had one; none is skipped:

| Control | Result | Rules | Source of the claims |
|---|---|---|---|
| `mach3` | new set, mill only | 12 | Using Mach3Mill 1.84 |
| `centroid-cnc12` | new set, mill only | 5 | Centroid CNC12 milling operator's manual |
| `haas-ngc-lathe` | new set | 15 | Haas NGC lathe operator's manual 96-8910 |
| `brother-speedio` | new set | 11 | Brother SPEEDIO CNC-D00 programming manual 69A799001 |
| `yasnac-lx3` | new set, lathe | 10 | YASNAC LX3 instruction manual TOE-C843-9.20D (exported by CamCraftLabs#435, batch 11) |
| `linuxcnc` | already generated (CamCraftLabs#125), unchanged | 26 | LinuxCNC 2.9 docs |
| `mach4` | already generated (CamCraftLabs#125), unchanged | 10 | Mach4 mill programming guide |
| `fanuc-16i-18i-mb` | new set, mill | 14 | GE Fanuc Series 16i/18i-MB operator's manual GFZ-63534EN/02 (exported by CamCraftLabs#435, batch 9) |
| `fanuc-21i-mb` | new set, mill | 8 | GE Fanuc Series 21i/210i-MB operator's manual GFZ-63614EN/01 (batch 9) |
| `fadal-cnc88` | new set, mill | 13 | Fadal user manual, April 2003 (batch 9) |

Every new rule is a `claims`, `requires_word` or `in_modal_group` rule of the existing generator: it names the verified ncfacts claims it rests on (`from_facts`), the drift test watches them, and each rule has a clean and a faulty program that the tests run. Each new set also has one good and one bad sample program in `tests/generated_samples.rs`, as have `linuxcnc` and `mach4`; those of the three batch 9 sets are in `tests/generated_batch9.rs`, because a file stays under 400 lines. The eight new sets are built into `nc-lint` (`--control`, and the new `nc-lint --list-controls`), into the fold-in crate `camcraft-nclint` (JSON copies), and so into the nc-lint web page's control picker, which lists every built-in set.

`sh scripts/nclint-regen.sh` rewrites every set from its spec and the data, rewrites the fold-in JSON copies, and runs the tests. The nc-lint page ([docs/tools/nc-lint.md](../tools/nc-lint.md)) says how to use it after a new ncfacts batch.

**Why.**
- Fanuc 16i/18i-MB, Fanuc 21i-MB and Fadal CNC88 were skipped at first, because a rule needs an exported, verified claim. Batch 9 (CamCraftLabs#435) then exported their claims, so each has a set. `emco-winnc-fanuc21-mb` is a different product (an EMCO emulation) and is not used for `fanuc-21i-mb`.
- The two Fanuc sets have no same-modal-group rule: the 16i/18i manual (p.62) says that the last code of a group in a block wins, and no 21i claim says that two are an error. Fadal's is a `warning`, as for Brother.
- The Fanuc claims say that M00, M01, M02, M30, M98, M99 and M198 share a block with no other M code. The check lists pairs with the usual codes (M03 to M06, M08, M09), so another code next to them, for example a builder's M code, gives no finding.
- On both Fanuc controls, G40 in the block of an arc, and G00 to G03 in the block of G73 (16i/18i: also G74), are warnings: the check does not know if compensation was on, and the control accepts the cycle block but cancels the cycle. On the 16i/18i, G41/G42 in an arc is a warning too, because its claim is only about the start of compensation; the 21i has a claim for both cases.
- Fadal limits: M6 may share a block with M3, M4 and M5 only (p.21), and the check looks for M7, M8, M9, M19 and M30; G40 and M6 in one block, which the manual refuses too, gives no finding. The range of M goes from -99 to 99.9, because M-60 to M-64 and codes such as M94.1 are valid.
- Mach3 and Centroid are mill only. Their data mixes mill and lathe manuals, and the lathe codes mean other things (Centroid lathe G73 is a pattern cycle; on the mill it is peck drilling), so a set that mixed them would flag good mill programs. The Mach3Turn modal groups (p.105) and the Centroid T-series cycle claims are left for lathe sets.
- Centroid has no same-modal-group rule: its mill manual (p.240) says that the last code of a group in a block wins, so two codes of one group are not an error there.
- Brother's same-modal-group rule is a `warning`: the claims put the codes in groups (p.30), but no claim says that two codes of one group in a block are an alarm on this control. Haas lathe's is an `error`: p.215 says that a G code conflicts with another of its modal group.
- Where a claim needs two words ("G10 requires L1 and P", "G83 requires Z, Q, R", "G76 requires D and K"), each word is its own rule, because `requires_word` takes one word of a list.
- Haas lathe cycles G81-G89 need F: the check takes an F from an earlier block too (`scope = "modal"`), so a post that states the feed once is not flagged and a cycle with no feed at all is.
- Mach3 `M98` has two forms (p.138): the internal call needs P, the external call names a file in round brackets (`M98 (filename) L~`) and has no P. `requires_word` gains `or_file`: a non-empty text in round brackets directly after the trigger code stands in for the word. MACH3-10 is the only rule that uses it, so a bare `M98` is still an error and an external call is not. Limit: a plain comment in that place (`M98 (call the pocket)`) reads as a file name, as the external form does not tell them apart.
- Brother G51, G11 and M98/M99/M198 (BROTHER-SPEEDIO-08, 09 and 10) are checked against other G codes only (`only_g_code`). Their claims (p.96, p.66, p.349 to 352) also forbid an M code in the block; that part is not checked, so `G51 P2000 M3`, `G11 M3` and `M98 P1000 M3` give no finding.
- Yasnac LX3 was skipped at first; batch 11 then exported its claims, so it has a set. It has no `requires_word` claims, so its rules come from the claims that name an alarm, an error, a forbidden pair, a range or a group. Its same-modal-group rule is a `warning`, as for Brother. Limits: the set reads the basic G codes, not the optional special G codes; compensation means G41/G42, because the checks do not read G43/G44 as nose radius compensation; G75 is not in the compensation rule, because no claim has it as its subject; G51 is checked against other G codes only.
- Mach3 checked against CamCraft's posted programs: the 13 Mach3 goldens of CamCraft `main` at `55a72c550` (`crates/app/tests/golden/nc/mach3/*.nc` and `synth_mach3.nc`) give no finding with the new set. The other seven new controls have no CamCraft post family yet, so they are not in the lane (`lane/families.toml` is unchanged).

**Dropped.**
- Rules from claims the check kinds cannot express exactly: Mach3 "G93 needs F in every G1/G2/G3 block" and "no canned cycle with G41/G42 or G93" (the claims name the cycle group, not each code, and the test of CamCraftLabs#125 needs one claim for each code a check acts on); Haas lathe "G02 R conflicts with I/K" (the claim subject is `G02 R`, not the code); Brother "R=0 not permitted" and "G93 requires F" (the meaning for a check is not clear from the claim).
- Yasnac LX3 claims that a check would read wrongly: M, S and T in a G111 block (no check kind forbids a word), G73 D 1 to 127 (D has other uses), no negative F or S (a macro call may pass them as arguments), and G50 alone in its block (G50 S is a spindle limit).
- Batch 9 claims that the checks cannot express: codes that conflict with a mode the engine does not track (Fanuc scaling, rotation, mirror image, polar and cylindrical interpolation; Fadal mirror image and rotation), G20/G21 changed inside a program, a move in a G39 block, and `G10` in a canned cycle (the claim is about parameter entry G10 L50 only). The ROBODRILL-only M06 claims of the 16i/18i manual are left out, because the set is for every machine with the control.
- Word ranges whose word other codes use too (Centroid `G04 P` 0.01 to 327.67, Haas `G154 P` 1 to 99, Brother `D` and `H` tables): `word_range` checks every P (or D, H) of every block and would flag good programs.
- A Rust `nc-lint gen --all` command: the JSON copies are written by the parity test (it needs `serde_json`, a dev-dependency of `nc-lint` only), so a short script that calls the generator and that test needs no new dependency.

**Cost to change.** A rule can be raised from `warning` to `error`, or a new rule added, by editing the spec and running the script; the tests check the result. A control without data needs its ncfacts export first.
