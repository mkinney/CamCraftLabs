# ncfacts export of knowledge-graph batch 36, batch 19: audit

Audit of batch 19 (CamCraftLabs#1611), one new control: `okuma-osp-p300m`, the Okuma OSP-P300 for machining centers. This completes the control: the first part (189 facts, the ones that the nc-lint rules rest on and those around them) stays byte-identical, and the rest of the programming manual is exported here. The rules follow the pilot and the earlier batches ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-19-held.md`](batch-19-held.md).

## Summary

| source | extracted | verified=yes | exported | held | dropped: unverified | dropped: clean room |
|---|---|---|---|---|---|---|
| Programming manual, ME33-022-R7 | 3754 | 3149 | 3078 | 51 `alarm_if` | 605 | 20 |
| Alarm and error list No. 1, ME37-008-R12 | 4679 | 3868 | 0 | whole source (incl. 811 unverified) | — | — |
| Alarm and error list No. 2, ME37-009-R10 | 3454 | 2979 | 0 | whole source (incl. 475 unverified) | — | — |
| **total** | **11887** | **9996** | **3078** | **8184** | **605** | **20** |

The 3078 exported lines are the 189 of the first part plus 2889 new ones. Two facts were in both parts with the same key, object and page (G44 in a fixed cycle, p. 124; how long a modal G code stays valid, p. 61); the line of the first part is kept. No claim is in the file twice. The rule set has 24 rules; the decision file says what the new facts change in them. The lathe set `okuma-osp-p300` is unchanged.

## a. Wording (no copied text)

Same method as the earlier batches: `subject`, `qualifier`, `object` and `note` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (the page and its two neighbours) flags the field. Flagged fields were rewritten in our own words; the whole export was then checked again.

| flagged facts | note flagged | object flagged | subject flagged | note reworded | object reworded | subject reworded | note dropped |
|---|---|---|---|---|---|---|---|
| 94 | 38 | 54 | 3 | 38 | 54 | 3 | 0 |

Re-check after the rewords: 0 fields with an 8-word run. (If a decimal such as 0.001 counts as two words, three notes have such a run: the unit lists of COPY P, p. 68, and of parameter bits 3 and 4, p. 246. They are values, not sentences.) The three subject rewords are two facts of the NC optional parameter "Z-axis return feedrate" of the fixed cycles and one fact of the error-data parameter of the cutter R compensation calculation; each subject had run long, so it is now the plain parameter name.

### The first part

In the first part each `object` and `note` has fewer than 8 words. The page check of the batch saw the longer wording. These fields are shorter than what it saw; each was read against its page again afterwards, and none had to change:

- **Objects (10):** M, S and T one per block (p. 72); S before or with M03/M04 (p. 72); M52, M53 and M54 `is_a` (p. 129); fixed cycle and plane (p. 131); schedule program and `$` (p. 270); tool length offset on one axis (p. 76).
- **Notes (all 36 of the first part):** G02 and G03 `takes_word` (4, p. 57); G15 and G16 `limit` and `takes_word` (4, p. 64); G30 P (p. 37); G41 and G42 `conflicts_with` (2 on p. 77, 2 on p. 124) and D (2, p. 77); G54 H (p. 76); G62 `conflicts_with` (p. 63); G71 Z (p. 139); G74 F, P and Q (p. 141); G81 `is_a` (p. 144); G84 F, P and Q (p. 147); G90 with G91 (p. 38); G97 with an axis move (p. 39); H `limit` and tool length offset (2, p. 76); M02 `is_a` (p. 297); M52 `is_a` and M54 `power_on_default` (2, p. 129); S `limit` (p. 72); fixed cycle `modal` (p. 131); the two program types (2, p. 14).

### The numbers of the modal groups

The code tables print one digit for groups 1 to 9. The facts write two (`01`), so that a rule for a group finds all its codes: G60 (p. 289) in the first part, and G172, G173, G178, G179 (p. 290) and NURBS (p. 293) in the second. A test holds all of them to two digits.

## b. Clean room

The rule of AGENTS.md and of the batch-6 Okuma audit: nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors, no probing-macro code, and no gauging variables of the kind the batch-6 audit dropped for the sibling Okuma controls. 20 facts are dropped by subject:

| subject | page | predicates | why |
|---|---|---|---|
| `VOK1` | 225 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| `VOK1` | 312 | is_a | gauging judgement/number variable written for measured-result printout |
| `VOK2` | 225 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| `VOK2` | 312 | is_a | gauging judgement/number variable written for measured-result printout |
| `VNUM` | 226 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| `VNUM` | 312 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| `VSPSB` | 244 | is_a, note (8) | spec code of the OEM measuring/probing maker-subprogram packages |
| `VSPSB` | 312 | is_a | spec code of the OEM measuring/probing maker-subprogram packages |

20 facts in all.

The same subjects were dropped for `okuma-osp-e100m`, `okuma-osp-p200m` and `okuma-osp5020m` in [`batch-6.md`](batch-6.md) and for `okuma-osp-u100m` in [`batch-11.md`](batch-11.md).

Kept on purpose as control behaviour, as in those batches: the touch probe and sensor M-codes M127 (touch probe ON), M144/M145 (touch sensor advance/retract), M367, M374/M375 (non-contact sensor, laser), M442–M447 (sensor air curtain, laser sensor mode); the sensor variables VSAP, VSCC* and VPRBR (touch probe stylus radius); G31 skip; G424; the MSB maker-subprogram file facts and VRCT (automatic MSB retry counter). No exported fact names a probe vendor; `crates/ncfacts/tests/data_batch_19.rs` checks this.

## c. Unverified

Only `verified` = `yes` is exported. A fact that the checker corrected (`fixed`) stays out, as before: 605 facts of the programming manual. This matters for the rules: the `R` word of most fixed cycles, and `M30` as program end, are `fixed` facts, and no rule rests on them.

## d. Private data and source

| control | `source` in data | `edition` |
|---|---|---|
| okuma-osp-p300m | Okuma OSP-P300S/P300M, OSP-P300SA/P300MA Programming Manual, ME33-022-R7 | in the number (R7) |

`extracted_at` is the date of the batch report. The control names and the two alarm-list titles stay as the batch report gives them.

## e. Bulk alarm and message lists

Both alarm lists are held whole, as for every closed manual: ME37-008-R12 (4679 facts) and ME37-009-R10 (3454 facts), in [`batch-19-held.md`](batch-19-held.md). The 51 `alarm_if` facts of the programming manual are held too; no rule rests on one. CamCraftLabs#1612 has the question of an alarm lookup.

Alarm numbers: the five VDOUT user-alarm-generator facts (p. 263) keep the class letter (A to D) but no alarm number, as the batch-6 audit did; `crates/ncfacts/tests/data_batch_19.rs` checks that no exported fact names an alarm number.

## Contradictions in the manual

The facts of both sides are kept, and no rule takes a side:

- **H of the tool length offset:** HA to HC and H100 to H999 (p. 76), but from 1 in the address table (p. 19).
- **Range of G codes:** up to 599 in the address table (p. 19), but the G code table goes on to G618.
- **T:** from 1 (p. 19) or from 0 (p. 72).
- **G71:** the level stays set (p. 139), but the code table marks G71 as valid for one block (p. 289).
- **G43:** p. 137 names it as the three-dimensional offset that a fixed cycle does not allow, but G43 cancels that offset and G44 turns it on (pp. 120, 123 and 288). P. 124 bans the offset in a fixed cycle without this mix-up, and the rule rests on p. 124.
- **G62:** the mirror image stays on (p. 62), but the code table marks G62 as valid for one block (p. 289).
- **G17 at power-on:** a parameter sets the plane (p. 56, and the mark in the table on p. 288), but the text on cutter radius compensation takes G17 as set (p. 77).
- **M238 and M239:** M238 turns the software override on and M239 turns it off (p. 74); the M code table has the two the other way round (p. 302).
- **M326 and M327:** M326 turns the torque monitor of synchronized tapping on and M327 turns it off (p. 75); the M code table has the two the other way round (p. 303).
- **Group 91:** G141, G148 and G154 are all active at power-on (p. 290), but a modal code is valid only until another code of its group comes (p. 61). The group has three functions, each with an off and an on code, and the rule compares only the two codes of one function.
- **VTPNO:** the pot number of a tool (pp. 256 and 315), but also the panel output data (p. 317).

`crates/ncfacts/tests/data_batch_19.rs` checks the groups, the modal marks and the power-on states: no other code has two values there, and no other group has two codes that are active at power-on. 191 subjects have more than one `is_a` fact. In 163 of them the texts differ in more than capital letters; those were read for this list.

## Check against the pages

A second reading, after the export, of the 2891 facts that the second part added:

- **Sample:** 80 facts, drawn with Python's `random.Random(1625).sample` from the added lines in file order, each compared with its cited page. They are on 58 pages: 27 `is_a`, 19 `note`, 14 `modal`, 8 `limit`, 4 `takes_word`, 4 `word_meaning`, 4 `in_modal_group`. **0 of 80 are wrong.**
- **Code tables, by script:** the timing and the modal mark of the M codes (pp. 297 to 308) and the modal and power-on marks of the G codes (pp. 288 to 292). 714 M code facts and 88 G code facts compared, 0 differ. M294, M295 and M296 have no modal mark in the table and were not compared.

The page numbers in this file and in the facts are those of the PDF. The printed number is 13 lower (PDF page 137 is P-124).
