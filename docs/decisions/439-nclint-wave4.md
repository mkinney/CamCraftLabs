---
issue: 439
summary: "nc-lint wave 4: generated rule sets for seven controls from verified ncfacts (Fanuc Macro B, g2core, GSK 218M, GSK 980TB, Haas classic lathe and mill, Heidenhain iTNC 530 ISO; 74 rules); Haas rotary, TNC 426 and TNC 620 skipped (step-table programs; Klartext only); a whole X/Y/Z on the Haas classic controls is an error, GSK 218M same-group codes are a warning, GSK 218M refuses `G90 G21` in one block"
---

## CamCraftLabs#439 - nc-lint rule sets for ten more controls (wave 4)

**Decided.**

- Generate rule sets for seven of the ten wave 4 controls with the existing generator (`nc-lint gen`, specs in `rules/generated/spec/`), unchanged. The sets hold 74 rules, and every rule names the `ncfacts` claims it rests on.

  | Control | Rules | Source of the claims |
  |---|---|---|
  | `fanuc-macro-b` | 4 | FANUC 30i/31i/32i-A user's manual B-63944EN/02; Hughes Armstrong Custom Macro B handout (group 12) |
  | `g2core` | 5 | g2core wiki |
  | `gsk-218m` | 8 | GSK218M programming and operation manual |
  | `gsk-980tb` | 13 | GSK980TB lathe user manual |
  | `haas-classic-lathe` | 16 | Haas lathe operator's manual 96-8700, Haas lathe programming workbook |
  | `haas-classic-mill` | 15 | Haas mill operator's manual 96-8000, Haas mill programming workbook |
  | `heidenhain-itnc530` | 13 | iTNC 530 DIN/ISO programming (ID 737760-24) and cycle programming (ID 670388-25) |

- Three controls are skipped:
  - `haas-rotary`: its program is a step table that is keyed in on the servo control or sent over RS-232, not a G-code program that a post writes. Of its claims, only two word ranges (N 1 to 99, L 1 to 999) could be checked, which is too few for a useful set.
  - `heidenhain-tnc426` and `heidenhain-tnc620`: every claim comes from the conversational (Klartext) manual. nc-lint reads word-address and Heidenhain ISO programs only, so no rule could see a Klartext block (`L X+10 R0 FMAX`, `TOOL CALL`).
- For the iTNC 530 only the claims of the DIN/ISO manual and of the cycle manual are used, and the set reads programs with the `heidenhain_iso` tokenizer, as the TNC 640 set does. Its rules check the program frame and end, the word format, the H word of the polar moves, the R word of chamfer, rounding and tangential approach, the L of a label, M128 and M120 with the codes they conflict with, the T range, and the cycle parameters Q201, Q206 and Q239.
- No claim is added to `data/ncfacts/`. Every rule rests on claims that are already there with a verified trust level.
- `conflicts_with` claims become same-block checks, as in wave 2: two codes that conflict must not share a block (`same_group`), and a code that conflicts with an arc or with compensation is refused in that state (`forbidden_while`). The Haas mill plane rule (G18, G19) and the GSK 980TB cycle and thread rule set `same_block`, so `G18 G41 D1` in one block is refused too. The other order on the Haas mill, G41 or G42 after an earlier block selected G18 or G19, is its own rule (HAAS-CLASSIC-MILL-15) with the `not_xy_plane` state of wave 8 (CamCraftLabs#443); the plane at program start is read as G17. The Haas lathe has two rules, because its claims differ: G74, G75, G76 and G92 conflict with compensation in general, so that rule sets `same_block`; the G70 to G73 claims speak of compensation that is active before the cycle call, so that rule does not. A "must appear without other G codes" claim becomes `only_g_code`.
- The Haas classic mill and lathe flag a whole X, Y, Z (lathe: X, Z, U, W) value without a decimal point as an error. The claims say the control takes it but reads it in the smallest unit (0.0001 in or 0.001 mm), so `X10` moves 0.001 in: the program runs and the part is wrong.
- The GSK 218M same-group rule is a warning: the claim says two codes of one group in a block are discouraged, not refused. The GSK 218M refuses G20 or G21 with another G code in the block, and G10 with another G code, because the claims say they are commanded alone. A post that writes `G90 G21` on one line gets an error on this control.
- The GSK 980TB rules on X with U and on Z with W in one move, and the G50 rule (an M, S or T word with a coordinate setting), are errors: the claims say the words conflict in one block. The G50 rule fires only when G50 has axis words, so `G50 S2000` is not touched.
- Codes that the data puts in two modal groups are left out of the `same_group` rules (Haas mill G52; Haas lathe G50/G51, G96/G97, G61/G64, G14/G15). GSK 218M group 09 (the canned cycles, with G22 to G38 in it in the data) and all group 00 codes are left out.
- Where a claim names one arc direction only (GSK 980TB and Haas lathe: G02 with R and I/K), the rule checks only that code.
- The g2core T range is 0 to 32: the T claim says 1 to 32, and the tool-table claim says slot 0 exists and is always the zero tool.
- The fold-in crate gets the seven JSON copies and its built-in list one line per control. As in wave 2, the built-in array of the fold-in crate becomes a slice and the parity test asks for a minimum number of sets, so the waves add their own lines without a count to change.
- Each set has a test in `crates/nc-lint/tests/wave4.rs`: the committed file is what the generator writes, each rule fires on its faulty program and not on its clean one, there is no drift, the rule counts are pinned, every code that a `claims` rule checks is named by a claim, and a sample program of each control (one good line, one bad line; the iTNC 530 sample has the program frame around them) gives exactly the expected finding.

**Why.**

- The generator, drift test and clean/fault programs are the same proof that CamCraftLabs#125 and wave 2 use; this wave adds specs only.
- Same-block and G-code-only checks never fire on a block that the claim allows, so they cannot refuse a good program for a reason the facts do not give.
- A set for a program form that nc-lint cannot read would give no findings and look like a clean bill; skipping it is honest.

**Dropped.**

- Range checks on a word that other codes use too (GSK 218M D, H, P and S; GSK 980TB T `0100 to 0800`, whose form is not clear; g2core `G10 L2 P`; iTNC 530 Q parameter numbers): `word_range` checks every word of that letter in every block and would flag good programs.
- Claims about word order in a block (Fanuc G65 and G66 before their arguments; GSK 980TB G65), nesting depths, parameter ranges, memory and hardware limits: no check kind expresses them.
- g2core `G10 L1`/`L10` need P: the subject is not one code, and `G10 L2` takes P as an option.
- Haas lathe `G50` needs S: the data also has G50 as a coordinate shift with X and Z, so the claim would flag good programs.
- Haas mill `G93` needs F: F goes on each inverse-time move, not on the G93 block, so a block check would flag good programs.
- The README count of controls and the lane family table: the README is shared by every wave, and the new controls have no CamCraft post family.

**Cost to change.** A rule change means editing its spec, running `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml`, `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`, and the count pin in `tests/wave4.rs`. A Klartext tokenizer would let the TNC 426 and TNC 620 claims become sets.
