# ncfacts full export, batch 1/7: audit

Audit of batch 1 of the full ncfacts export (CamCraftLabs#2): 14 controls, `adtech-hc`, `agie-agievision`, `bridgeport-dx32`, `brother-speedio`, `brother-tc-s2d`, `brother-tc225`, `buildbotics`, `carbide-motion`, `carvera`, `centroid-cnc12`, `charmilles-sinker`, `charmilles-wedm`, `cincinnati-a2100di`, `cincinnati-cl-laser`. The rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-1-held.md`](batch-1-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| adtech-hc | 482 | 434 | 434 | 0 | 0 | 0 | 48 | 0 | 0 | 0 | 0 | 0 |
| agie-agievision | 249 | 201 | 7 | 0 | 0 | 0 | 48 | 0 | 194 | 0 | 0 | 0 |
| bridgeport-dx32 | 110 | 106 | 105 | 1 | 0 | 0 | 4 | 0 | 1 | 0 | 0 | 0 |
| brother-speedio | 3141 | 2711 | 2202 | 25 | 14 | 0 | 430 | 274 | 235 | 0 | 0 | 0 |
| brother-tc-s2d | 551 | 470 | 403 | 1 | 8 | 0 | 81 | 31 | 36 | 0 | 0 | 0 |
| brother-tc225 | 287 | 271 | 208 | 3 | 0 | 0 | 16 | 0 | 63 | 0 | 0 | 0 |
| buildbotics | 281 | 259 | 257 | 1 | 0 | 0 | 22 | 0 | 2 | 0 | 0 | 0 |
| carbide-motion | 47 | 43 | 36 | 0 | 0 | 0 | 4 | 0 | 7 | 0 | 0 | 0 |
| carvera | 170 | 169 | 169 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| centroid-cnc12 | 1249 | 1154 | 1120 | 6 | 6 | 0 | 95 | 12 | 22 | 0 | 0 | 0 |
| charmilles-sinker | 135 | 128 | 105 | 0 | 0 | 0 | 7 | 0 | 23 | 0 | 0 | 0 |
| charmilles-wedm | 1823 | 1588 | 1476 | 10 | 1 | 0 | 235 | 101 | 11 | 0 | 0 | 0 |
| cincinnati-a2100di | 2280 | 2051 | 2016 | 6 | 12 | 0 | 229 | 0 | 35 | 0 | 0 | 0 |
| cincinnati-cl-laser | 598 | 553 | 493 | 7 | 0 | 0 | 45 | 33 | 27 | 0 | 0 | 0 |
| **total** | **11403** | **10138** | **9031** | **60** | **41** | **0** | **1265** | **451** | **656** | **0** | **0** | **0** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| adtech-hc | 0 | 0 | 0 | 0 | 0 | 0 |
| agie-agievision | 0 | 0 | 0 | 0 | 0 | 0 |
| bridgeport-dx32 | 1 | 1 | 0 | 1 | 0 | 0 |
| brother-speedio | 38 | 25 | 14 | 25 | 14 | 0 |
| brother-tc-s2d | 9 | 1 | 8 | 1 | 8 | 0 |
| brother-tc225 | 3 | 3 | 0 | 3 | 0 | 0 |
| buildbotics | 1 | 1 | 0 | 1 | 0 | 0 |
| carbide-motion | 0 | 0 | 0 | 0 | 0 | 0 |
| carvera | 0 | 0 | 0 | 0 | 0 | 0 |
| centroid-cnc12 | 12 | 6 | 6 | 6 | 6 | 0 |
| charmilles-sinker | 0 | 0 | 0 | 0 | 0 | 0 |
| charmilles-wedm | 11 | 10 | 1 | 10 | 1 | 0 |
| cincinnati-a2100di | 17 | 6 | 12 | 6 | 12 | 0 |
| cincinnati-cl-laser | 7 | 7 | 0 | 7 | 0 | 0 |

Most flagged fields were address-letter lists of canned cycles and macro keyword lists; they were rewritten as unordered sets (alphabetical) or as a count plus a grouping, which keeps the members but loses the manual's order. Repeated alarm-text notes were reworded to say which alarm class is raised without repeating the alarm text.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped: none.

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement compensation X (3-point circle)>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement compensation X (corner)>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement compensation Y (3-point circle)>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement compensation Y (corner)>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement compensation Z (workpiece top surface)>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement motion>` | 1 | parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement speed 1>` | 3 | limit, parameter_controls, unit_of | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Automatic workpiece measurement speed 2>` | 3 | limit, parameter_controls, unit_of | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Return stroke after automatic workpiece measurement>` | 1 | limit | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Stop point before automatic workpiece measurement>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Tolerance 1 for automatic workpiece measurement>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Tolerance 2 for automatic workpiece measurement>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `<Travel limit distance in automatic workpiece measurement>` | 2 | limit, parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G10 L98` | 9 | conflicts_with, is_a, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G10 L98 P` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G10 L98 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G10 L99` | 10 | conflicts_with, is_a, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G10 L99 P` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G10 L99 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G120` | 8 | alarm_if, is_a, modal, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G120 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G120 X` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G120 Y` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G120 Z` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121` | 20 | alarm_if, is_a, modal, note, requires_word, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 D` | 2 | note, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 J` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 K` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 L` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 R` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 X` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 Y` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G121 Z` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122` | 13 | conflicts_with, is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 D` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 J` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 R` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 X` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 Y` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G122 Z` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123` | 13 | conflicts_with, is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 D` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 J` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 R` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 X` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 Y` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G123 Z` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G124` | 12 | is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G124 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G124 Q` | 1 | limit | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G125` | 12 | is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G125 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G125 Q` | 1 | limit | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G126` | 11 | is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G126 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G126 Q` | 1 | limit | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G127` | 12 | is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G127 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G127 Q` | 1 | limit | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G128` | 7 | is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G128 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G128 X` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G128 Y` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G128 Z` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129` | 20 | alarm_if, is_a, modal, note, requires_word, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 D` | 2 | note, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 I` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 J` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 K` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 L` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 R` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 X` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 Y` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G129 Z` | 1 | word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G168` | 11 | cancelled_by, in_modal_group, is_a, modal, note, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `G168 Q` | 2 | limit, word_meaning | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-speedio | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | `automatic-workpiece-measurement` | 20 | alarm_if, conflicts_with, note | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G120` | 4 | alarm_if, is_a, modal, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G121` | 4 | alarm_if, is_a, requires_word, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G122` | 3 | is_a, same_block, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G123` | 1 | is_a | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G124` | 2 | is_a, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G125` | 1 | is_a | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G126` | 1 | is_a | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G127` | 1 | is_a | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G128` | 2 | is_a, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G129` | 1 | is_a | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G168` | 4 | conflicts_with, is_a, modal, takes_word | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G168 Q` | 1 | limit | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `User Parameter 7 (MEASURING MOTION)` | 1 | parameter_controls | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `automatic-measurement` | 3 | alarm_if | built-in workpiece measuring cycle (measuring-cycle chapter); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 T-Series (Lathe) Operator's Manual, G and M code chapters | `M290` | 6 | is_a, note, takes_word | probe digitizing cycle (measures the part surface); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 T-Series (Lathe) Operator's Manual, G and M code chapters | `M290 L` | 1 | word_meaning | probe digitizing cycle (measures the part surface); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 T-Series (Lathe) Operator's Manual, G and M code chapters | `M290 P` | 1 | word_meaning | probe digitizing cycle (measures the part surface); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 T-Series (Lathe) Operator's Manual, G and M code chapters | `M290 Q` | 1 | word_meaning | probe digitizing cycle (measures the part surface); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 T-Series (Lathe) Operator's Manual, G and M code chapters | `M290 R` | 1 | word_meaning | probe digitizing cycle (measures the part surface); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 Milling Machine Operators Manual | `M290` | 1 | takes_word | probe digitizing cycle (measures the part surface); dropped as a whole subject |
| centroid-cnc12 | Centroid CNC12 Milling Machine Operators Manual | `M60` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `ALIGN EDGE cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `ALIGN HOLES cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `CENTER cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `CORNER cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `EXTERNAL CENTERING cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `GUIDES MEASURING cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `GUIDES SETUP cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `Installed options bit 3` | 1 | parameter_controls | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `MIDDLE cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `PART ALIGNMENT cycle` | 3 | is_a, limit, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `VERTICAL ALIGNMENT cycle` | 2 | is_a, note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | `measuring cycles` | 1 | note | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `CAL command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `CEN command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `CRN command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `EXC command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `EXM command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `GME command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `MID command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `MTOL command word` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | `PAL command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `CEN` | 3 | is_a, takes_word, unit_of | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `MID` | 3 | is_a, takes_word, unit_of | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `ALIGN EDGE cycle` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `CORNER cycle` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `CRN command word` | 1 | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `EXTERNAL CENTERING cycle` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `GUIDE ADJUSTMENT cycle` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `HOLE ALIGNMENT cycle` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| charmilles-wedm | Charmilles Technologies Robofil 300/310/500/510 Pocket guide | `MIDDLE cycle` | 1 | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `#519` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `#520` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `#521` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `#529` | 2 | is_a, note | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `#530` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `#531` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700` | 3 | alarm_if, is_a, requires_word | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 A` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 B` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 C` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 D` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 F` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 X` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9700 Y` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9701` | 2 | alarm_if, requires_word | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9709` | 1 | is_a | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9712` | 9 | alarm_if, conflicts_with, is_a, limit, note, requires_word, takes_word | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9712 R` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9712 U` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9712 V` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |
| cincinnati-cl-laser | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | `G65 P9712 X` | 1 | word_meaning | probing/measuring macro program (O9xxx macro cycle); dropped as a whole subject |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G10` | takes_word | G10 L98/L99 work offset from measurement result (measuring-cycle chapter) |
| brother-tc-s2d | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | `G10` | takes_word | G10 L98/L99 work offset from measurement result (measuring-cycle chapter) |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G71` | modal | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G71` | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G71` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G71` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G71` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G71` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G72` | modal | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G72` | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G72` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G72` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G72` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G72` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73` | modal | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G73 H` | word_meaning | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G78` | modal | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G78` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G78` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | modal | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | modal | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79 B` | word_meaning | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79 P` | word_meaning | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G79 Q` | word_meaning | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G940` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G940` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G940` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G940` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G940` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G941` | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G941` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G941` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G942` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G942` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G942` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G942` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G943` | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G943` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G943` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G945` | is_a | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G945` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G945` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G945` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G945` | takes_word | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |
| charmilles-wedm | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | `G945 A` | limit | wire-touch measuring/alignment cycle (multi-touch centring, alignment or guide measuring); all facts of the code in this manual |

No batch-1 source is a probing-macro or measuring-cycle manual, and none is from Autodesk/HSMWorks or about another vendor's CAM posts, so no whole document is dropped. Dropped by subject: the built-in automatic workpiece measuring cycles of the Brother SPEEDIO and TC-S2D manuals (G120-G129, G168, G10 L98/L99 and their settings), the Charmilles Robofil multi-touch centring/alignment/guide-measuring cycles and their command words (G71-G73, G78, G79, G940-G945; CEN, MID, PAL, CAL ...), the Cincinnati CL laser edge-detection macro programs (G65 P9700-P9712 and their common variables) and the Centroid M60/M290 digitizing cycles. Kept on purpose as plain control behaviour: skip and probe moves (G31, G38.x, G131/G132, Centroid M115/M116/M125/M126, Charmilles single-contact edge finding G70/EDG and the SP1-SP3 contact-sense commands), probe arm/disarm and tool-setter M-codes and parameters, the Carvera G32 bed-levelling grid probe (motion compensation, not part measurement), and the 9000-range program and alarm numbers of macro B that are not probing code.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_1.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| adtech-hc | 48 |
| agie-agievision | 48 |
| bridgeport-dx32 | 4 |
| brother-speedio | 430 |
| brother-tc-s2d | 81 |
| brother-tc225 | 16 |
| buildbotics | 22 |
| carbide-motion | 4 |
| carvera | 1 |
| centroid-cnc12 | 95 |
| charmilles-sinker | 7 |
| charmilles-wedm | 235 |
| cincinnati-a2100di | 229 |
| cincinnati-cl-laser | 45 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private-data scan of every exported subject, qualifier, object and note found no hits (no paths, hosts, e-mail, names, library terms or URLs), so no exception or extra reword was needed.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| adtech-hc | `ADT-HC4200-4300-Ed9` | ADTECH ADT-HC4200/4300 Flame/Plasma Controller User Manual |  | no part number or edition on the title page |
| adtech-hc | `ADT-HC4500-UM` | ADTECH ADT-HC4500 CNC Flame/Plasma Controller User Manual |  | no part number or edition on the title page |
| adtech-hc | `ADT-HC6500-Software` | ADTECH ADT-HC6500 Flame/Plasma Controller User Manual (Software) |  | no part number or edition on the title page |
| adtech-hc | `ADT-HC8200-XT20100820` | ADTECH ADT-HC8200 Flame/Plasma Cutting Machine CNC System User's Manual |  | no part number or edition on the title page |
| agie-agievision | `AGIE-C4.13-Messages-05.2003` | AGIE Agiecut/Agietron AGIEVISION C4.13 Messages | 05.2003 | valid for AGIEVISION CUT 03.xx and TRON 01.02 on |
| bridgeport-dx32 | `Bridgeport-DX32-11041860-R0-1993-02` | Bridgeport DX32 CNC Operators Manual, Code No. 11041860 | Rev. 0, February 1993 |  |
| brother-speedio | `CNC-D00-Programming-2021-2023` | Brother SPEEDIO CNC-D00 Programming Manual (NC) 69A799001 | revision (9) |  |
| brother-tc-s2d | `693205001` | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC Programming Manual 693205001 | 0912(12) | title page dated 2009/08/27 |
| brother-tc225 | `Brother-TC215-TC225-Instruction-Inch` | Brother TC-215/TC-225 Instruction Manual (Inch) |  | scanned; title from the cover, no part number printed |
| buildbotics | `Buildbotics-Config-Variables` | Buildbotics Controller Configuration Variables |  | firmware documentation page |
| buildbotics | `Buildbotics-Manual-v2.0.8` | Buildbotics Controller Manual (V2.0.8), buildbotics.com | V2.0.8 | web page |
| buildbotics | `Buildbotics-gcode-cheatsheet` | Buildbotics firmware: G-code reference page (docs-gcode template) |  | web UI help page from the open-hardware Buildbotics firmware sources |
| carbide-motion | `Carbide3D-grbl-alarm-codes` | Carbide 3D Guides: GRBL Alarm Codes (Carbide Motion) |  | web page; Carbide 3D's own text, not the Grbl project's |
| carbide-motion | `Carbide3D-supported-gcodes` | Carbide 3D Guides: Supported G-codes (Carbide Motion) |  | web page |
| carvera | `Carvera-Supported-Codes` | Makera Wiki: Supported Codes (Carvera) |  | web page |
| centroid-cnc12 | `Acorn-CNC12-Macro-Programming` | Centroid Acorn CNC12 Macro Programming | CNC12 V4.20+ |  |
| centroid-cnc12 | `CNC12-Lathe-G-and-M-Codes` | Centroid CNC12 T-Series (Lathe) Operator's Manual, G and M code chapters |  | chapter extract; no edition printed |
| centroid-cnc12 | `CNC12-Mill-Operator-Codes` | Centroid CNC12 Milling Machine Operators Manual | CNC12 V5.42+ |  |
| centroid-cnc12 | `CNC12-PLC-Programming-rev8` | Centroid CNC PLC and CNC Functions Programming Manual | CNC12 v5.x+ |  |
| charmilles-sinker | `AgieCharmilles-SP1-SP3-User-Manual-C-2010` | GF AgieCharmilles SP 1 - SP 3 User Manual C, Id. No. 372.350.319/06 | 03.2010 | scanned; title from the cover |
| charmilles-wedm | `140-000-392-H-2004-07` | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Options manual 140 000 392 | Ver. H, 07.2004 |  |
| charmilles-wedm | `205-952-110-F-1999-12-part1` | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 1/3 | Ver. F, 12.1999 |  |
| charmilles-wedm | `205-952-110-F-1999-12-part2` | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3 | Ver. F, 12.1999 |  |
| charmilles-wedm | `205-952-110-F-1999-12-part3` | Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 3/3 | Ver. F, 12.1999 |  |
| charmilles-wedm | `205-976-110-H-2005-11` | Charmilles ROBOFIL 240SL/440SL/240cc/440cc/380/X90 Programming manual 205 976 110 | Ver. H, 11.2005 |  |
| charmilles-wedm | `205-976-210-2008-01` | GF AgieCharmilles FI X40 CC/SL/SLP Programming manual 205 976 210 | 01.2008 |  |
| charmilles-wedm | `Robofil-300-310-500-510-Pocket-guide` | Charmilles Technologies Robofil 300/310/500/510 Pocket guide |  | scanned; title from the cover, no part number printed |
| cincinnati-a2100di | `91204426A001` | Cincinnati Machine Menu Book 4: Programming Guide, A2100Di Control, Publication No. 91204426A001 | Issue 1A, October 2002 |  |
| cincinnati-cl-laser | `EM-423-R-02-11` | Cincinnati CL-707, CL-7A and CL-800 Laser System Programming Manual EM-423 | R-02/11 |  |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide.

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| adtech-hc | 0 | 0 | 0 |
| agie-agievision | 194 | 0 | 194 |
| bridgeport-dx32 | 1 | 0 | 1 |
| brother-speedio | 235 | 0 | 235 |
| brother-tc-s2d | 36 | 0 | 36 |
| brother-tc225 | 63 | 0 | 63 |
| buildbotics | 2 | 0 | 2 |
| carbide-motion | 7 | 0 | 7 |
| carvera | 0 | 0 | 0 |
| centroid-cnc12 | 22 | 0 | 22 |
| charmilles-sinker | 23 | 0 | 23 |
| charmilles-wedm | 11 | 0 | 11 |
| cincinnati-a2100di | 35 | 0 | 35 |
| cincinnati-cl-laser | 27 | 0 | 27 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_1.rs`).
