# ncfacts export of knowledge-graph batch 36, batch 19: audit

Audit of batch 19 (CamCraftLabs#1611), one new control: `okuma-osp-p300m`, the Okuma OSP-P300 for machining centers. This completes the control: the first part (187 facts the nc-lint rules rest on) stays byte-identical, and the rest of the programming manual is exported here. The rules follow the pilot and the earlier batches ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-19-held.md`](batch-19-held.md).

## Summary

| source | extracted | verified=yes | exported | held | dropped: unverified | dropped: clean room |
|---|---|---|---|---|---|---|
| Programming manual, ME33-022-R7 | 3754 | 3149 | 3078 | 51 `alarm_if` | 605 | 20 |
| Alarm and error list No. 1, ME37-008-R12 | 4679 | 3868 | 0 | whole source (incl. 811 unverified) | — | — |
| Alarm and error list No. 2, ME37-009-R10 | 3454 | 2979 | 0 | whole source (incl. 475 unverified) | — | — |
| **total** | **11887** | **9996** | **3078** | **8184** | **605** | **20** |

The 3078 exported lines are the 187 of the first part plus 2891 new ones. The first part is unchanged and the rule set stays at 22 rules; the generator, which derives the groups of rule `OKUMA-OSP-P300M-01` from the data, now adds G33 to group 01 (a verified group 1 motion command, p. 288). The lathe set `okuma-osp-p300` is unchanged.

## a. Wording (no copied text)

Same method as the earlier batches: `subject`, `qualifier`, `object` and `note` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (the page and its two neighbours) flags the field. Flagged fields were rewritten in our own words; the whole export was then checked again.

| flagged facts | note flagged | object flagged | subject flagged | note reworded | object reworded | subject reworded | note dropped |
|---|---|---|---|---|---|---|---|
| 94 | 38 | 54 | 3 | 38 | 54 | 3 | 0 |

Re-check after the rewords: 0 fields with an 8-word run. The three subject rewords are two facts of the NC optional parameter "Z-axis return feedrate" of the fixed cycles and one fact of the error-data parameter of the cutter R compensation calculation; each subject had run long, so it is now the plain parameter name.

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
