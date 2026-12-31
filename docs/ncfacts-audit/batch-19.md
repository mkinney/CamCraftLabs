# ncfacts export of knowledge-graph batch 36, batch 19 (first part): audit

Audit of batch 19 (CamCraftLabs#1611), one new control: `okuma-osp-p300m`, the Okuma OSP-P300 for machining centers. **This is a part of the control, not the whole of it.** It holds the facts that the nc-lint rules rest on and the facts around them: work offsets, tool length offset, return level, fixed cycles, tapping, program end. The rest of the programming manual follows under the same issue.

## Summary

| source | extracted | verified=yes | exported here | held: `alarm_if` | dropped: unverified | verified, still to export |
|---|---|---|---|---|---|---|
| Programming manual, ME33-022-R7 | 3754 | 3149 | 187 | 51 | 605 | 2911 |
| Alarm and error list No. 1, ME37-008-R12 | 4679 | 3868 | 0 | whole source | 811 | 0 |
| Alarm and error list No. 2, ME37-009-R10 | 3454 | 2979 | 0 | whole source | 475 | 0 |
| **total** | **11887** | **9996** | **187** | | **1891** | **2911** |

## a. Wording (no copied text)

The rule of the earlier batches is: no run of 8 or more consecutive words of the cited page. The page texts were **not** compared for this part. Instead each `object` and `note` has fewer than 8 words, so it cannot hold such a run; `crates/ncfacts/tests/data_batch_19.rs` checks this. For that, longer objects and notes were shortened in our own words, or the note was left out. The full export compares with the page texts as before.

## b. Clean room

No probing or measuring-cycle fact is in this part. The full export checks the rest of the manual for them.

## c. Unverified

Only `verified` = `yes` is exported. A fact that the checker corrected (`fixed`) stays out, as before. This matters for the rules: the `R` word of most fixed cycles, and `M30` as program end, are `fixed` facts.

## d. Private data and source

| control | `source` in data | `edition` |
|---|---|---|
| okuma-osp-p300m | Okuma OSP-P300S/P300M, OSP-P300SA/P300MA Programming Manual, ME33-022-R7 | in the number (R7) |

`extracted_at` is the date of the batch report.

## e. Bulk alarm and message lists

Both alarm lists are held whole, as for every closed manual. The 51 `alarm_if` facts of the programming manual are held too; no rule rests on one. A list by key and page comes with the full export. CamCraftLabs#1612 has the question of an alarm lookup.

## Contradictions in the manual

The facts of both sides are kept, and no rule takes a side:

- **H of the tool length offset:** HA to HC and H100 to H999 (p. 76), but from 1 in the address table (p. 19).
- **Range of G codes:** up to 599 in the address table (p. 19), but the G code table goes on to G618.
- **T:** from 1 (p. 19) or from 0 (p. 72).
- **G71:** the level stays set (p. 139), but the code table marks G71 as valid for one block (p. 289).
