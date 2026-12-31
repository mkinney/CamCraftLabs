# ncfacts export of knowledge-graph batch 36, batch 19 (first part): audit

Audit of batch 19 (CamCraftLabs#1611), one new control: `okuma-osp-p300m`, the Okuma OSP-P300 for machining centers. **This is a part of the control, not the whole of it.** It holds the facts that the nc-lint rules rest on and the facts around them: work offsets, tool length offset, return level, fixed cycles, tapping, program end. The rest of the programming manual follows under the same issue.

## Summary

| source | extracted | verified=yes | exported here | held: `alarm_if` | dropped: unverified | verified, still to export |
|---|---|---|---|---|---|---|
| Programming manual, ME33-022-R7 | 3754 | 3149 | 189 | 51 | 605 | 2909 |
| Alarm and error list No. 1, ME37-008-R12 | 4679 | 3868 | 0 | whole source | 811 | 0 |
| Alarm and error list No. 2, ME37-009-R10 | 3454 | 2979 | 0 | whole source | 475 | 0 |
| **total** | **11887** | **9996** | **189** | | **1891** | **2909** |

## a. Wording (no copied text)

The rule of the earlier batches is: no run of 8 or more consecutive words of the cited page. The page texts were **not** compared for this part. Instead each `object` and `note` has fewer than 8 words, so it cannot hold such a run; `crates/ncfacts/tests/data_batch_19.rs` checks this. For that, longer objects and notes were shortened in our own words, or the note was left out. The full export compares with the page texts as before.

The page check of the batch saw the longer wording. These fields are shorter than what it saw; each was read against its page again afterwards, and none had to change:

- **Objects (10):** M, S and T one per block (p. 72); S before or with M03/M04 (p. 72); M52, M53 and M54 `is_a` (p. 129); fixed cycle and plane (p. 131); schedule program and `$` (p. 270); tool length offset on one axis (p. 76).
- **Notes (all 36 of this part):** G02 and G03 `takes_word` (4, p. 57); G15 and G16 `limit` and `takes_word` (4, p. 64); G30 P (p. 37); G41 and G42 `conflicts_with` (2 on p. 77, 2 on p. 124) and D (2, p. 77); G54 H (p. 76); G62 `conflicts_with` (p. 63); G71 Z (p. 139); G74 F, P and Q (p. 141); G81 `is_a` (p. 144); G84 F, P and Q (p. 147); G90 with G91 (p. 38); G97 with an axis move (p. 39); H `limit` and tool length offset (2, p. 76); M02 `is_a` (p. 297); M52 `is_a` and M54 `power_on_default` (2, p. 129); S `limit` (p. 72); fixed cycle `modal` (p. 131); the two program types (2, p. 14).

The group of G60 is written `01`, as for the other codes of the group; the table prints one digit for all of them (pp. 288 and 289).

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
- **G43:** p. 137 names it as the three-dimensional offset that a fixed cycle does not allow, but G43 cancels that offset and G44 turns it on (pp. 120, 123 and 288). P. 124 bans the offset in a fixed cycle without this mix-up, and the rule rests on p. 124.

The page numbers in this file and in the facts are those of the PDF. The printed number is 13 lower (PDF page 137 is P-124).
