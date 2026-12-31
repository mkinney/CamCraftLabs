---
issue: 1611
summary: "Okuma OSP-P300 for machining centers as its own control okuma-osp-p300m, apart from the lathe set okuma-osp-p300: full export of its facts (3078) and 22 nc-lint rules; no rule where the manual is silent or contradicts itself; both alarm lists held whole"
---

## CamCraftLabs#1611 - Okuma OSP-P300 for machining centers

**Decided.**

- The mill gets its own id, `okuma-osp-p300m`. The lathe set `okuma-osp-p300` does not change.
- 187 facts of the programming manual ME33-022-R7 are exported as a first part. The audit is [`docs/ncfacts-audit/batch-19.md`](../ncfacts-audit/batch-19.md).
- 22 generated rules: 6 errors, 16 warnings.
- Both alarm lists stay held.

**Why.** The same code means something else on the two controls: G71 is a thread cycle on the lathe and the return level of the fixed cycles on the mill. One set for both would refuse right programs.

A rule is an `error` when a claim says that two things cannot meet in one block, or that a code stands alone. It is a `warning` when the control runs the last code, when no claim names a reaction, or when the check follows a state (a block with a variable is not read and can end the state).

**Dropped.** Points on which the manual is silent or contradicts itself, so there is no rule:

- **R, Z and F of a fixed cycle:** no claim says that they are required. The OSP-P200M set has such rules from its own manual.
- **H of G15, G16 and G56:** a claim says that the codes take H, none that they need it. The H range is open too: G15 gives 0 to 200, but up to 400 sets are an option; the tool length offset has two ranges (pp. 19 and 76).
- **G04 without a time:** the control takes the last time again (p. 61).
- **Range of G codes:** the code table goes past the range of the address table.
- **Shift amount of G76 and G87:** the claims are `alarm_if`, and those are held.
- **M53 without G71 before it** (p. 139): sure in the manual, but no check kind reads the order of two codes. A test marks the place.
- **Synchronized tapping (G274, G282, G283, G284):** the state "a fixed cycle is active" does not follow them.

**Also taken.** The set reads `$` at the start of a line as a continued line, as the other OSP sets do. The claim for it is about schedule programs (p. 270).

**Cost to change.** Edit the spec and run `sh scripts/nclint-regen.sh`. `crates/nc-lint/tests/okuma_osp_p300m.rs` pins the counts and holds the programs.

## CamCraftLabs#1611 - the full export of okuma-osp-p300m (second part)

**Decided.**

- The full export of the programming manual: 3078 facts, the 187 of the first part byte-identical plus 2891 new. The audit is [`docs/ncfacts-audit/batch-19.md`](../ncfacts-audit/batch-19.md), the held lists [`batch-19-held.md`](../ncfacts-audit/batch-19-held.md).
- Wording: `subject`, `qualifier`, `object` and `note` compared with the cited page and its two neighbours for runs of 8 or more consecutive words. 94 facts were flagged and all reworded in our own words (38 notes, 54 objects, 3 subjects); no note was dropped; the re-check found 0 runs.
- Clean room: the 20 facts of `VOK1`, `VOK2`, `VNUM` and `VSPSB` are dropped, the batch-6 Okuma rule (gauging judgement/number variables for measured-result printout; the spec code of the OEM measuring maker-subprogram packages). Kept as control behaviour: the touch sensor and probe M-codes (M127, M144/M145, M367, M374/M375, M442-M447), the sensor variables (VSAP, VSCC*, VPRBR), G31, G424, the MSB file facts and VRCT.
- Alarm numbers: the five VDOUT user-alarm-generator facts (p. 263) keep the class letter (A to D) but no alarm number, as batch 6 did. The batch test checks that no exported fact names an alarm number.
- Held: both alarm lists whole (ME37-008-R12: 4679 facts, ME37-009-R10: 3454) and the 51 `alarm_if` facts of the programming manual.
- The rule set stays at 22 rules (6 errors); the second part adds no rule. One generated detail changes: `OKUMA-OSP-P300M-01` (same_group) gains G33 in group 01, because the full export carries the verified claim that G33 is a group 1 motion command (p. 288); the generator derives the groups of the rule from the data. The lathe set `okuma-osp-p300` is unchanged.

**Why.** The new facts are reference knowledge: variable tables, parameter lists, display states, the G-code and M-code tables. The claims the rules rest on were exported in the first part, and the manual's contradictions (the H range, the G-code range, T from 0 or 1, G71 modal) are what keep the rules from going further. The alarm lists stay held because a complete set of (alarm number, condition) pairs is the alarm-lookup question of CamCraftLabs#1612, and `data/` must not carry alarm numbers (batches 6 and 19).

**Dropped.** No new rules in this part: a rule change would need its own review, and the manual is silent or contradicts itself on every candidate (the list above). The 605 `fixed` facts of the manual stay out, as in every batch.

**Cost to change.** The data file grows by editing the export and the counts in the audit and the batch test. The rules change through the spec and `sh scripts/nclint-regen.sh`, as in the first part.
