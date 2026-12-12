## CamCraftLabs#363 - nc-lint rule sets for ten more controls, and one regenerate command

**Decided.** Of the ten controls the issue names, five get a new generated rule set, two already had one, and three are skipped:

| Control | Result | Rules | Source of the claims |
|---|---|---|---|
| `mach3` | new set, mill only | 12 | Using Mach3Mill 1.84 |
| `centroid-cnc12` | new set, mill only | 5 | Centroid CNC12 milling operator's manual |
| `haas-ngc-lathe` | new set | 15 | Haas NGC lathe operator's manual 96-8910 |
| `brother-speedio` | new set | 11 | Brother SPEEDIO CNC-D00 programming manual 69A799001 |
| `yasnac-lx3` | new set, lathe | 10 | YASNAC LX3 instruction manual TOE-C843-9.20D (exported by CamCraftLabs#435, batch 11) |
| `linuxcnc` | already generated (CamCraftLabs#125), unchanged | 26 | LinuxCNC 2.9 docs |
| `mach4` | already generated (CamCraftLabs#125), unchanged | 10 | Mach4 mill programming guide |
| `fanuc-16i-18i-mb` | skipped | - | no `data/ncfacts/fanuc-16i-18i-mb.jsonl` in this repository |
| `fanuc-21i-mb` | skipped | - | no `data/ncfacts/fanuc-21i-mb.jsonl` |
| `fadal-cnc88` | skipped | - | no `data/ncfacts/fadal-cnc88.jsonl` |

Every new rule is a `claims`, `requires_word` or `in_modal_group` rule of the existing generator: it names the verified ncfacts claims it rests on (`from_facts`), the drift test watches them, and each rule has a clean and a faulty program that the tests run. Each new set also has one good and one bad sample program in `tests/generated.rs`, as have `linuxcnc` and `mach4`. The five new sets are built into `nc-lint` (`--control`, and the new `nc-lint --list-controls`), into the fold-in crate `camcraft-nclint` (JSON copies), and so into the nc-lint web page's control picker, which lists every built-in set.

`sh scripts/nclint-regen.sh` rewrites every set from its spec and the data, rewrites the fold-in JSON copies, and runs the tests. The README's nc-lint section says how to use it after a new ncfacts batch.

**Why.**
- The three skipped controls have no exported claims in `data/ncfacts/`. The control facts live in the owner's local fact store; a control enters this repository only through the export and the audit of [ncfacts-audit.md](../ncfacts-audit.md) (no manual text, public source title, alarm-list hold-out). That export is a step of its own and cannot be done from here, and a rule without an exported, verified claim would break the rule "rules come only from verified ncfacts claims". `emco-winnc-fanuc21-mb` is a different product (an EMCO emulation) and is not used for `fanuc-21i-mb`. When a batch exports these controls, a spec file is all a set needs (README, "Regenerate the rule sets").
- Mach3 and Centroid are mill only. Their data mixes mill and lathe manuals, and the lathe codes mean other things (Centroid lathe G73 is a pattern cycle; on the mill it is peck drilling), so a set that mixed them would flag good mill programs. The Mach3Turn modal groups (p.105) and the Centroid T-series cycle claims are left for lathe sets.
- Centroid has no same-modal-group rule: its mill manual (p.240) says that the last code of a group in a block wins, so two codes of one group are not an error there.
- Brother's same-modal-group rule is a `warning`: the claims put the codes in groups (p.30), but no claim says that two codes of one group in a block are an alarm on this control. Haas lathe's is an `error`: p.215 says that a G code conflicts with another of its modal group.
- Where a claim needs two words ("G10 requires L1 and P", "G83 requires Z, Q, R", "G76 requires D and K"), each word is its own rule, because `requires_word` takes one word of a list.
- Haas lathe cycles G81-G89 need F: the check takes an F from an earlier block too (`scope = "modal"`), so a post that states the feed once is not flagged and a cycle with no feed at all is.
- Mach3 `M98` has two forms (p.138): the internal call needs P, the external call names a file in round brackets (`M98 (filename) L~`) and has no P. `requires_word` gains `or_file`: a non-empty text in round brackets directly after the trigger code stands in for the word. MACH3-10 is the only rule that uses it, so a bare `M98` is still an error and an external call is not. Limit: a plain comment in that place (`M98 (call the pocket)`) reads as a file name, as the external form does not tell them apart.
- Brother G51, G11 and M98/M99/M198 (BROTHER-SPEEDIO-08, 09 and 10) are checked against other G codes only (`only_g_code`). Their claims (p.96, p.66, p.349 to 352) also forbid an M code in the block; that part is not checked, so `G51 P2000 M3`, `G11 M3` and `M98 P1000 M3` give no finding.
- Yasnac LX3 was skipped at first; batch 11 then exported its claims, so it has a set. It has no `requires_word` claims, so its rules come from the claims that name an alarm, an error, a forbidden pair, a range or a group. Its same-modal-group rule is a `warning`, as for Brother. Limits: the set reads the basic G codes, not the optional special G codes; compensation means G41/G42, because the checks do not read G43/G44 as nose radius compensation; G75 is not in the compensation rule, because no claim has it as its subject; G51 is checked against other G codes only.
- Mach3 checked against CamCraft's posted programs: the 13 Mach3 goldens of CamCraft `main` at `55a72c550` (`crates/app/tests/golden/nc/mach3/*.nc` and `synth_mach3.nc`) give no finding with the new set. The other four new controls have no CamCraft post family yet, so they are not in the lane (`lane/families.toml` is unchanged).

**Dropped.**
- Rules from claims the check kinds cannot express exactly: Mach3 "G93 needs F in every G1/G2/G3 block" and "no canned cycle with G41/G42 or G93" (the claims name the cycle group, not each code, and the test of CamCraftLabs#125 needs one claim for each code a check acts on); Haas lathe "G02 R conflicts with I/K" (the claim subject is `G02 R`, not the code); Brother "R=0 not permitted" and "G93 requires F" (the meaning for a check is not clear from the claim).
- Yasnac LX3 claims that a check would read wrongly: M, S and T in a G111 block (no check kind forbids a word), G73 D 1 to 127 (D has other uses), no negative F or S (a macro call may pass them as arguments), and G50 alone in its block (G50 S is a spindle limit).
- Word ranges whose word other codes use too (Centroid `G04 P` 0.01 to 327.67, Haas `G154 P` 1 to 99, Brother `D` and `H` tables): `word_range` checks every P (or D, H) of every block and would flag good programs.
- A Rust `nc-lint gen --all` command: the JSON copies are written by the parity test (it needs `serde_json`, a dev-dependency of `nc-lint` only), so a short script that calls the generator and that test needs no new dependency.

**Cost to change.** A rule can be raised from `warning` to `error`, or a new rule added, by editing the spec and running the script; the tests check the result. A control without data needs its ncfacts export first.
