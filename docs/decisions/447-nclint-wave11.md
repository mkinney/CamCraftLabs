---
issue: 447
summary: "nc-lint wave 11: generated rule sets for five controls from verified ncfacts (FANUC 16i/18i-TB 13 rules, FANUC 20-TA 6, FluidNC 3, Heidenhain MillPlus 12, Heidenhain TNC 415 DIN/ISO 6; 40 rules); TNC 128, TNC 131/135 and Huazhong HNC-21M are skipped (Klartext only; positioning-control dialogue; machine parameters and one coordinate limit); FANUC 16i/18i-MB and 21i-MB already have their sets from CamCraftLabs#363; a rule is an error only where the claim says the word is required or names the control's reaction"
---

## CamCraftLabs#447 - nc-lint rule sets, wave 11

**Decided.** Five controls get a generated rule set, 40 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` (`--control <name>`) and the fold-in crate.

| Control | Rules | Errors | Warnings | Dialect |
|---|---|---|---|---|
| `fanuc-16i-18i-tb` | 13 | 2 | 11 | word address |
| `fanuc-20-ta` | 6 | 1 | 5 | word address |
| `fluidnc` | 3 | 1 | 2 | word address |
| `heidenhain-millplus` | 12 | 10 | 2 | word address |
| `heidenhain-tnc415` | 6 | 1 | 5 | `heidenhain_iso` |

The issue names ten controls. The other five:

- `fanuc-16i-18i-mb` and `fanuc-21i-mb` already have generated sets on main: CamCraftLabs#363 built them (14 and 8 rules) from the same `data/ncfacts/` files (commit `9eb4003b`). This PR leaves them as they are and adds no second set.
- `heidenhain-tnc128` is skipped: every claim comes from the Klartext (conversational) manual. nc-lint reads word-address and Heidenhain ISO programs only, so no rule could see a Klartext block, as with the TNC 426 and TNC 620 in wave 4 (CamCraftLabs#439).
- `heidenhain-tnc135` is skipped: the TNC 131/135 is a positioning control programmed in its own dialogue (`TOOL CALL`, `CYCL DEF 3`, `LBL`), not in G code or DIN/ISO. Its claims are the dialogue's entries and their limits.
- `huazhong-hnc21m` is skipped: its 110 claims are machine parameters (servo gains, soft limits, DNC baud rates) with their units, and notes on the unit (axes, work coordinate systems, pitch compensation points). The one claim on program text is the largest coordinate, 99999.999 mm (p.9). A range rule on X, Y and Z would need to know how the control reads a value without a decimal point (as a whole millimetre or as the least increment), and no claim of this control says so: the rule could flag good programs.

**Why.** A rule is an `error` only when a claim says so and the check reads everything that it needs:

- the claim names the control's reaction: FANUC-16I-18I-TB-01 (G68 or G69 with other commands raises an alarm, p.438), FANUC-20-TA-02 (G02 or G03 in the compensation start-up block raises an alarm, p.149), FLUIDNC-03 (error 22 when a G1, G2 or G3 line in G93 has no F, p.8), HEIDENHAIN-TNC415-02 (G41 or G42 with M114 gives the error message SEQUENCE CN NOT PERMITTED, p.169);
- a `requires_word` claim that states the need: FANUC-16I-18I-TB-06 (G68.1 needs R, p.239) and the ten MillPlus word rules (G4 X, the cycle depth Z, the pocket and groove X and Y, R, J, K, Y of G83, P of G78, T of M66 and M67).

It is a `warning` when:

- the claim says that a code takes a word, not that it needs it, and the rule is inferred: HEIDENHAIN-TNC415-04 to 06 (R for G24 to G27, L for G98, F for G04). The TNC7 set of wave 5 has G24/G25 R and G98 L as errors; the TNC 415 claims say only that the codes take the word;
- the conflict has a silent consequence or none is named: FANUC-16I-18I-TB-04 (R with I, J, K: R wins), TB-05 (a group 01 code in a rigid tapping block cancels the cycle), TB-02, TB-03, TB-07, TB-08, FANUC-20-TA-01, HEIDENHAIN-TNC415-03, HEIDENHAIN-MILLPLUS-12;
- a group rule: FANUC-20-TA-03, FLUIDNC-01 and 02, HEIDENHAIN-MILLPLUS-11. The claims say the codes share a group and (FluidNC) that a line may not hold two of one group, but not what the control does;
- the range or count has no documented reaction: FANUC-16I-18I-TB-09 to 13 (O, N, S range; up to three M codes and one S code in a block), FANUC-20-TA-04 to 06, HEIDENHAIN-TNC415-01 (a program ends with M02 or M30).

Limits of the sets, on purpose:

- FANUC 16i/18i-TB has no same-group rule: the manual says the last code of a group in a block wins (p.64), as the 16i/18i-MB set of CamCraftLabs#363 found for its manual.
- FANUC 20-TA has three G code systems (p.49). The group rule keeps G00 to G03 and G40 to G42 (claimed as "same code in all three systems") and G98 and G99 (group 05, p.68). G21, G24, G32, G33, G78, G79, G92 and G94 are claimed as group 01 codes of one system only (G21 is a thread cycle in system C, and metric input otherwise, p.87); group 03 is left out because G90 is claimed for system B only. All are left out of the rule.
- FANUC-16I-18I-TB-03 and FANUC-20-TA-02 read the arc mode, not whether compensation was on: they also fire when G41 or G42 is given again on an arc. For the 20-TA a claim (p.161) says that also corrupts the arc; for the TB set it is a warning, as in the MB set.
- The G-only checks (`only_g_code`) of TB-01, TB-02 and TB-07 cover the G-code part of "no other commands in the block".
- HEIDENHAIN-TNC415-03 leaves out G06 and G12: their claims (p.151, p.161) say those arcs may carry radius compensation. The TNC 415 set has no program frame rule: the frame check knows the `N99999999 %` end block of the newer controls, and this control's data names only N99999 as the last block number (p.96).
- MillPlus parameter words (`I2=`, `N1=`, `E1=`, `X53=`) hold an `=`, so the tokenizer reads such a block as a macro statement and no rule checks it. The claims that a code needs such a word (G62 `I2=`, G149 and G150 `N1=`, G6 cubic `X53=`) are not rules, and G62 is left out of the R rule because its blocks always hold `I2=`.
- FLUIDNC-02 pairs M9 with M7 and with M8 but not M7 with M8: the wiki says both coolants can be on together (p.11).

**Dropped.** Checks whose claims depend on a mode the tool does not track, on a machine parameter, or that no check kind can read:

- 16i/18i-TB: the G68.1 rotation mode conflicts (G17 to G19, G27 to G30, G50, G54 to G59 while it is active, p.316), G07.1 and G60 mode conflicts, the B-axis and spindle-positioning blocks (`must be alone`, M, S, T in their own block), the R range of the nine-digit option, and the G04 X and P ranges (they depend on the increment system).
- 20-TA: the X range (p.109): no claim of this control says how a value without a decimal point is read (as millimetres or as the least increment), so the range could flag good programs; G04 P "no decimal point" (no check kind refuses a decimal point), the eight-digit limit (p.89, no check kind counts digits), G20/G21 "not switched during a program" (no program-wide check).
- FluidNC: the probe alarms of G38.2 and G38.4 (need the probe state) and the arc geometry alarm of G2 (error 33, needs arc maths).
- MillPlus: the G7, G8, G141, G180 and G182 mode conflicts (no state for those modes), the N first-word rule (no check kind), G70 with G71 elsewhere in the program (only the same block is checked, by rule 11), and the G98/G99 graphics window words (the object is a list, not one word).
- TNC 415: the H range ±360° (p.155) is the polar angle; G12 and G13 also take H as the total incremental angle of a helix (p.160), which that range claim does not cover, and `word_range` checks every H word; the G04 F range and the G72 F scale range (F is also the feed, and `word_range` has no code condition); the Q parameter range (a parameter number, which no check kind reads) and the label number range 0 to 254 (p.175: `word_range` would check every L word, and no claim says L is used only for labels).

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet, as in waves 2 to 10, and `scripts/nclint-regen.sh` still names only the test files it named before (`generated.rs` covers every spec, the new ones included). The count of `alarm_if` claims that `crates/nc-lint/tests/generated.rs` pins goes from 132 to 133 (FLUIDNC-03).

**Cost to change.** Edit the spec, run `sh scripts/nclint-regen.sh` (or `nc-lint gen` for that control and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`). The wave test `crates/nc-lint/tests/wave11.rs` pins the rule count of each set. A Klartext tokenizer would let the TNC 128 claims become rules.
