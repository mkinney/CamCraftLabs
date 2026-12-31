---
issue: 1611
summary: "Okuma OSP-P300 for machining centers as its own control okuma-osp-p300m, apart from the lathe set okuma-osp-p300: full export of its facts (3078) and 24 nc-lint rules; no rule where the manual is silent or contradicts itself; both alarm lists held whole"
---

## CamCraftLabs#1611 - Okuma OSP-P300 for machining centers

**Decided.**

- The mill gets its own id, `okuma-osp-p300m`. The lathe set `okuma-osp-p300` does not change.
- 189 facts of the programming manual ME33-022-R7 are exported as a first part. The audit is [`docs/ncfacts-audit/batch-19.md`](../ncfacts-audit/batch-19.md).
- 23 generated rules: 6 errors, 17 warnings. The second part below adds one.
- Both alarm lists stay held.

**Why.** The same code means something else on the two controls: G71 is a thread cycle on the lathe and the return level of the fixed cycles on the mill. One set for both would refuse right programs.

A rule is an `error` when a claim says that two things cannot meet in one block, or that a code stands alone. It is a `warning` when the control runs the last code, when no claim names a reaction, or when the check follows a state (a block with a variable is not read and can end the state).

Two codes of one modal group in a block are a finding because a modal code is valid only until another code of its group comes (p. 61), so one of the two is lost. This takes in the fixed cycles with G80 (group 11) and G53 with G54 to G59 (group 10). The manual does not say which code stays, so these rules are warnings. G20 with G21 is a finding for another reason: each raises an alarm when the control is set to the other unit (p. 65).

**Dropped.** Points on which the manual is silent or contradicts itself, so there is no rule:

- **R, Z and F of a fixed cycle:** no claim says that they are required. The OSP-P200M set has such rules from its own manual.
- **H of G15, G16 and G56:** a claim says that the codes take H, none that they need it. The H range is open too: G15 gives 0 to 200, but up to 400 sets are an option; the tool length offset has two ranges (pp. 19 and 76).
- **G04 without a time:** the control takes the last time again (p. 61).
- **Range of G codes:** the code table goes past the range of the address table.
- **Shift amount of G76 and G87:** the claims are `alarm_if`, and those are held.
- **M53 without G71 before it** (p. 139): sure in the manual, but no check kind reads the order of two codes. A test marks the place.
- **G15 with G16 in one block** (group 4): G15 stays, G16 is for its own block only (p. 64), and the manual does not say what the two do together.
- **G43 in a fixed cycle:** p. 137 bans it as the three-dimensional offset, but G43 is the cancel code of that offset (pp. 123 and 288). The rule has G44, which p. 124 bans in a fixed cycle.
- **Synchronized tapping (G274, G282, G283, G284):** the facts of these codes were not in the first part. The second part below has them, and the state "a fixed cycle is active" follows the codes now.

**Also taken.** The set reads `$` at the start of a line as a continued line, as the other OSP sets do. The claim for it is about schedule programs (p. 270).

**Cost to change.** Edit the spec and run `sh scripts/nclint-regen.sh`. `crates/nc-lint/tests/okuma_osp_p300m.rs` pins the counts and holds the programs.

## CamCraftLabs#1611 - the full export of okuma-osp-p300m (second part)

**Decided.**

- The full export of the programming manual: 3078 facts, the 189 of the first part byte-identical plus 2889 new. The audit is [`docs/ncfacts-audit/batch-19.md`](../ncfacts-audit/batch-19.md), the held lists are in [`batch-19-held.md`](../ncfacts-audit/batch-19-held.md).
- Wording: `subject`, `qualifier`, `object` and `note` compared with the cited page and its two neighbours for runs of 8 or more consecutive words. 94 facts were flagged and all reworded in our own words (38 notes, 54 objects, 3 subjects); no note was dropped; the re-check found 0 runs.
- Clean room: the 20 facts of `VOK1`, `VOK2`, `VNUM` and `VSPSB` are dropped, the batch-6 Okuma rule (gauging judgement/number variables for measured-result printout; the spec code of the OEM measuring maker-subprogram packages). Kept as control behaviour: the touch sensor and probe M-codes (M127, M144/M145, M367, M374/M375, M442-M447), the sensor variables (VSAP, VSCC*, VPRBR), G31, G424, the MSB file facts and VRCT.
- Alarm numbers: the five VDOUT user-alarm-generator facts (p. 263) keep the class letter (A to D) but no alarm number, as batch 6 did. The batch test checks that no exported fact names an alarm number.
- Held: both alarm lists whole (ME37-008-R12: 4679 facts, ME37-009-R10: 3454) and the 51 `alarm_if` facts of the programming manual.
- The set has 24 rules (6 errors, 18 warnings). One is new, three find more:
  - **Rule 01** (two codes of one modal group) gets new members from the facts: G33, G172, G173, G178 and G179 in the group of G00 to G03 (pp. 288 and 290), and G281 in the group of the fixed cycles (p. 291). It also gets 14 more groups, each a function that is turned off and on or has two modes: 22, 72, 78, 90, 92, 105, 108, 109, 110, 115, 122, 123, 138 and 140 (pp. 288, 290 and 292).
  - **Rule 24** (new, a warning) compares the off and on code of each function of group 91: G141/G142, G148/G149, G154/G155 (p. 290).
  - **Rules 11 and 12** (what must not come while a fixed cycle is active) now follow G79, G272, G273, G274, G281, G282, G283 and G284 as well. The code table calls each of them a fixed cycle (pp. 289 and 291), and the `cycles` key of the spec names them. M06 after G284 now gives a finding.

**Why.** The new facts are reference knowledge: variable tables, parameter lists, display states, the G-code and M-code tables. The alarm lists stay held because a complete set of (alarm number, condition) pairs is the alarm-lookup question of CamCraftLabs#1612, and `data/` must not carry alarm numbers (batches 6 and 19).

The bans of p. 137 are for "a fixed cycle". The chapter there describes G73 to G89 only, but the code table uses the same name for synchronized tapping and the deep-hole cycles, so the bans are read for them too. The two rules are warnings.

Group 91 is not in rule 01 as a whole: the off codes of its three functions are all active at power-on (p. 290), so a block that turns all three off is right.

**Every group with two or more G codes.** There are 36. Rule 01 has 25 of them. Four are compared by another rule: 03 (rule 06), 10 (rules 05 and 23), 12 (rule 02) and 91 (rule 24). The other seven are open and give no finding:

| Group | Codes | Why no rule |
|---|---|---|
| 04 | G15, G16 | G15 stays, G16 is for its own block only: see the first part. |
| 17 | G31, G413 | G31 is for its own block only (p. 288), so no lasting state is lost. No claim says what the two skip functions do together. |
| 20 | G92, G96 | Both are for their own block only (p. 289). No claim says that they exclude each other. |
| 32 | G100 to G115 | All are for their own block only (pp. 289 and 290). They call macros, and no claim says how many calls a block takes. |
| 77 | G501, G580 | The two ends of a range of macro codes (p. 292). What each code does is not in the facts. |
| 95 | G165, G166 | Both are for their own block only (p. 290). No claim says what the control does with the two directions in one block. |
| 112 | G480 to G483 | They mark the start and the end of a shape definition (p. 292), not a function that is on or off. No claim says whether a block may have two of the marks. |

Many codes of rule 01 have no fact on whether they stay valid. The code table marks the codes that are for their own block only (p. 292), and no fact gives these codes that mark. A test compares the groups of the facts with this list.

**Dropped.**

- **G272 to G274 and G282 to G284 in rule 01:** the group of these codes is not among the verified facts, so `G80 G284` in one block gives no finding. A test marks the place.
- **A motion code after the cycle in one block:** `G81 G01 ...`, then `M06`, gives no finding, but `G01 G81 ...` does. By p. 138 both should. The cause is older than this control and shared by all: CamCraftLabs#1646.
- **A rule on M238, M239, M326 or M327:** the text and the M code table say the opposite of each other (pp. 74 and 302, 75 and 303). The audit lists the contradictions.
- The 605 facts of the manual that the checker corrected stay out, as in every batch.

**Cost to change.** The data file grows by editing the export and the counts in the audit and the batch test. The rules change through the spec and `sh scripts/nclint-regen.sh`, as in the first part.
