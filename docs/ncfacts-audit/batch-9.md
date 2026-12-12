# ncfacts full export, batch 9/11: audit

Audit of batch 9 of the full ncfacts export (CamCraftLabs#435: the kg controls that batches 1-7 of CamCraftLabs#2 did not have): 14 controls, `doosan-puma-tt-31i`, `dynapath-delta`, `emco-winnc-sinumerik-operate-mc`, `emco-winnc-sinumerik810-tc`, `fadal-cnc88`, `fanuc-0i-ma`, `fanuc-15i-mb`, `fanuc-16i-18i-mb`, `fanuc-16i-18i-tb`, `fanuc-20-ta`, `fanuc-21i-mb`, `fluidnc`, `heidenhain-millplus`, `heidenhain-tnc128`. The rules are the ones of batches 1-7, with the batch 6 alarm-number rule applied to every control (section e). The base rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-9-held.md`](batch-9-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| doosan-puma-tt-31i | 886 | 746 | 596 | 11 | 3 | 0 | 140 | 0 | 147 | 0 | 0 | 3 |
| dynapath-delta | 1588 | 1195 | 1084 | 13 | 6 | 0 | 393 | 66 | 45 | 0 | 0 | 0 |
| emco-winnc-sinumerik-operate-mc | 667 | 653 | 569 | 10 | 1 | 0 | 14 | 1 | 83 | 0 | 0 | 0 |
| emco-winnc-sinumerik810-tc | 223 | 205 | 205 | 1 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 |
| fadal-cnc88 | 2246 | 1890 | 1736 | 21 | 18 | 0 | 356 | 101 | 53 | 0 | 0 | 0 |
| fanuc-0i-ma | 1077 | 825 | 815 | 2 | 1 | 0 | 252 | 0 | 10 | 0 | 0 | 0 |
| fanuc-15i-mb | 1835 | 1561 | 1525 | 30 | 5 | 0 | 274 | 0 | 20 | 0 | 0 | 16 |
| fanuc-16i-18i-mb | 4391 | 3325 | 3023 | 92 | 16 | 0 | 1066 | 0 | 298 | 0 | 0 | 4 |
| fanuc-16i-18i-tb | 2587 | 1940 | 1735 | 46 | 5 | 0 | 647 | 0 | 200 | 0 | 0 | 5 |
| fanuc-20-ta | 649 | 487 | 469 | 11 | 0 | 0 | 162 | 0 | 15 | 0 | 0 | 3 |
| fanuc-21i-mb | 2466 | 1867 | 1694 | 34 | 4 | 0 | 599 | 0 | 173 | 0 | 0 | 0 |
| fluidnc | 150 | 136 | 136 | 0 | 1 | 0 | 14 | 0 | 0 | 0 | 0 | 0 |
| heidenhain-millplus | 2430 | 2380 | 2142 | 34 | 30 | 0 | 50 | 207 | 31 | 0 | 0 | 0 |
| heidenhain-tnc128 | 1150 | 968 | 947 | 7 | 0 | 0 | 182 | 11 | 10 | 0 | 0 | 0 |
| **total** | **22345** | **18178** | **16676** | **312** | **90** | **0** | **4167** | **386** | **1085** | **0** | **0** | **31** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| doosan-puma-tt-31i | 14 | 11 | 3 | 11 | 3 | 0 |
| dynapath-delta | 19 | 13 | 6 | 13 | 6 | 0 |
| emco-winnc-sinumerik-operate-mc | 11 | 10 | 1 | 10 | 1 | 0 |
| emco-winnc-sinumerik810-tc | 1 | 1 | 0 | 1 | 0 | 0 |
| fadal-cnc88 | 35 | 18 | 17 | 21 | 18 | 0 |
| fanuc-0i-ma | 3 | 2 | 1 | 2 | 1 | 0 |
| fanuc-15i-mb | 34 | 30 | 5 | 30 | 5 | 0 |
| fanuc-16i-18i-mb | 104 | 92 | 16 | 92 | 16 | 0 |
| fanuc-16i-18i-tb | 51 | 46 | 5 | 46 | 5 | 0 |
| fanuc-20-ta | 11 | 11 | 0 | 11 | 0 | 0 |
| fanuc-21i-mb | 38 | 34 | 4 | 34 | 4 | 0 |
| fluidnc | 1 | 0 | 1 | 0 | 1 | 0 |
| heidenhain-millplus | 61 | 34 | 30 | 34 | 30 | 0 |
| heidenhain-tnc128 | 7 | 7 | 0 | 7 | 0 | 0 |

Most flagged fields were address-letter and word lists (sorted alphabetically, grouped, or given in reverse order when the page already sorts them), FANUC parameter bit descriptions, MillPlus modal-word lists and G320 axis-number codes, and Fadal command code lists. 130 notes and objects named an alarm or error number; the number was removed and the behaviour kept ('raises an alarm'). Three Fadal fields named the probe vendor and were reworded without it. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped:

- `fadal-cnc88` / Fadal User Manual, Section 15: Touch Probes: **95** facts. touch-probe chapter of the Fadal User Manual: the L9101 fixed probing subroutine, the tool-setting utility cycle and probing macro examples; dropped as a measuring chapter (batch 2/4 rule); G31/G31.1 stay from Section 3

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G1-ERR` | 2 | note | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SPG1` | 4 | note | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SPG1-MAS` | 1 | note | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SPGO` | 7 | is_a, takes_word | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SPO` | 9 | is_a, note, takes_word, word_meaning | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `TPO` | 2 | is_a, note | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `probe calibration` | 1 | note | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `probe event` | 2 | note, takes_word | DynaPath probe event cycles, their stored datum offsets and the probing macro examples |
| fadal-cnc88 | Fadal User Manual, Section 6: Fixed Subroutines | `L9101` | 1 | is_a | Fadal L9101 fixed probing subroutine (built-in measuring cycle) |
| fadal-cnc88 | Fadal User Manual, Section 10: Error Messages | `BAD R1 USING L91 AT N=` | 1 | note | Fadal L9101 fixed probing subroutine (built-in measuring cycle) |
| fadal-cnc88 | Fadal User Manual, Section 10: Error Messages | `L9101` | 2 | note, takes_word | Fadal L9101 fixed probing subroutine (built-in measuring cycle) |
| fadal-cnc88 | Fadal User Manual, Section 18: Macros | `L9101` | 1 | note | Fadal L9101 fixed probing subroutine (built-in measuring cycle) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G45` | 30 | alarm_if, conflicts_with, is_a, limit, modal, note, requires_word, same_block, takes_word | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G45 L` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G45 M25` | 1 | is_a | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G45 X1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G46` | 30 | alarm_if, is_a, limit, modal, note, requires_word, same_block, takes_word | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G46 E` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G46 I/J/K` | 3 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G46 M26` | 1 | is_a | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G46 N=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49` | 18 | alarm_if, conflicts_with, is_a, modal, note, same_block, takes_word | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 B` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 B1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 E` | 2 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 N1=` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 N2=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 N=` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 R` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 R1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 X` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 X1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 Y` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 Y1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 Z` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G49 Z1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50` | 34 | conflicts_with, is_a, modal, note, requires_word, takes_word | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 B1` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 B1=` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 C1` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 C1=` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 C2` | 3 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 I` | 2 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 J` | 2 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 K` | 2 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 L` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 L1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 N=` | 3 | limit, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 R1=` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 T` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 X1` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 X1=` | 2 | note, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 Y1` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `G50 Z1` | 1 | word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `L5=` | 1 | alarm_if | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `L6=` | 1 | note | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `M25` | 10 | is_a, modal, note, same_block, takes_word, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `M26` | 10 | is_a, modal, same_block, takes_word, word_meaning | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC242` | 1 | parameter_controls | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC292` | 1 | parameter_controls | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `R5=` | 1 | alarm_if | MillPlus measuring functions (G45/G46 measuring, G49 tolerance check, G50 result processing, M25/M26 tool measuring and probe calibration, ring gauge MCs, tool-measuring wear limits) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `GLOBAL DEF 120` | 1 | is_a | TNC 128 touch-probe cycle data (batch 4 rule) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `GLOBAL DEF PROBING` | 1 | is_a | TNC 128 touch-probe cycle data (batch 4 rule) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `Q320` | 3 | is_a, limit, note | TNC 128 touch-probe cycle data (batch 4 rule) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `machine-specific touch probe cycles` | 1 | limit | TNC 128 touch-probe cycle data (batch 4 rule) |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `A` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `A` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `A` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `F` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G0` | takes_word | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G0` | takes_word | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G0` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G0` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G0` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G1` | takes_word | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G2` | takes_word | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G8` | modal | DynaPath table probe G8/G9 cycles |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `G9` | modal | DynaPath table probe G8/G9 cycles |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `L` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `L` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `M0` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `M30` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `Probe Protect` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `Probe Protect` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SOV` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SPM` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `SPP` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `T` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `V` | word_meaning | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `conversational ERR event` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `conversational symbolic variables` | note | DynaPath probing macro examples (SPGO, SPG1), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `event type` | note | DynaPath probe event type |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `probe diameter offset` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `probe type` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `probe-cycle` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `spindle probe G0` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `spindle probe G1` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `spindle probe G2` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `spindle probe G3` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `spindle probe G4` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `spindle probe stylus runout` | limit | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `table probe G8` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| dynapath-delta | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual | `table probe G9` | note | DynaPath probe event chapter (calibrate, find surface/center, adjust cycles), dropped by page range |
| emco-winnc-sinumerik-operate-mc | EMCO WinNC for Sinumerik Operate Mill Software description, Ref.-No. EN 1848 | `MD28082` | parameter_controls | names the measuring cycles (single fact, batch 4 rule) |
| fadal-cnc88 | Fadal User Manual, Section 8: Commands | `UT` | note | Fadal tool-setting probe cycle (batch 3/5 rule) |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC117` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC117` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC118` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC120` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC3155` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC84` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC842` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC843` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC844` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC845` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC847` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `MC850` | parameter_controls | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `Q3=9999` | is_a | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-millplus | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | `Q3=9999` | alarm_if | MillPlus measuring-function chapter (G45-G50), dropped by page range |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `Q260` | is_a | TNC 128 touch-probe global data (GLOBAL DEF 120) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `Q260` | limit | TNC 128 touch-probe global data (GLOBAL DEF 120) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `Q301` | is_a | TNC 128 touch-probe global data (GLOBAL DEF 120) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `Q301` | limit | TNC 128 touch-probe global data (GLOBAL DEF 120) |
| heidenhain-tnc128 | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | `Q301` | word_meaning | TNC 128 touch-probe global data (GLOBAL DEF 120) |

One whole source was dropped: Section 15 (Touch Probes) of the Fadal User Manual, a measuring chapter with the L9101 fixed probing subroutine, the tool-setting cycle and probing macro examples (95 facts); Fadal G31/G31.1 stay from Section 3. Dropped by subject or page range: the Fadal L9101 subroutine in the other sections and the UT tool-setting option; the DynaPath Delta probe event chapter (spindle and table probe calibrate, find-surface, find-centre and adjust cycles), the SPO/TPO reads of the stored probe datum offsets and the SPGO/SPG1 probing macro examples; the MillPlus measuring functions G45, G46, G49 and G50 with M25/M26, the ring-gauge and measuring machine constants and the tool-measuring wear limits (the G45-G50 chapter by page range); the TNC 128 touch-probe cycle data (GLOBAL DEF PROBING/120, Q320, and Q260/Q301 as probe parameters, machine-specific probe cycles 500-599); and one EMCO Operate fact that names the measuring cycles. Kept on purpose as control behaviour: FANUC G31 with its multistage, high-speed and torque-limit skip, G36/G37 automatic tool offset and length measurement and the #5061 skip-position variables; Fadal G31/G31.1 and the probe-select M-codes (vendor name removed); the DynaPath single probe moves SPM/TPM, probe protect SPP/TPP/SPD/TPD and contact-point reads PCP/PCZ; MillPlus G145 (single linear probing move, like MEAS in batch 7), G148 probe status and the M24/M27/M28 probe on/off codes; FluidNC G38.2-G38.9 single probe moves; the Doosan Q-setter interlocks.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_9.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| doosan-puma-tt-31i | 140 |
| dynapath-delta | 393 |
| emco-winnc-sinumerik-operate-mc | 14 |
| emco-winnc-sinumerik810-tc | 18 |
| fadal-cnc88 | 356 |
| fanuc-0i-ma | 252 |
| fanuc-15i-mb | 274 |
| fanuc-16i-18i-mb | 1066 |
| fanuc-16i-18i-tb | 647 |
| fanuc-20-ta | 162 |
| fanuc-21i-mb | 599 |
| fluidnc | 14 |
| heidenhain-millplus | 50 |
| heidenhain-tnc128 | 182 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan found no local paths, hosts, e-mail addresses, personal names or library terms in the exported fields; four FANUC message objects with the word LAN (the Ethernet file-transfer function) were accepted as control text and are now held as bulk-list facts.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| doosan-puma-tt-31i | `TT31iPGE90-ba3` | Doosan Infracore Programming Manual for FANUC 31i Controls, PUMA TT 2500 / TT 1800 / TT 1500, TT31i PGE90-ba3 |  | machine builder's programming manual; no edition or date printed |
| dynapath-delta | `DynaPath-Delta-40M-50M-60M-UM` | Autocon DynaPath Delta 40M/50M/60M Computer Numerical Controls Customer Manual |  | scanned copy; no part number or edition printed; title and maker from the cover |
| emco-winnc-sinumerik-operate-mc | `EMCO-WinNC-Sinumerik-Operate-Mill-1848` | EMCO WinNC for Sinumerik Operate Mill Software description, Ref.-No. EN 1848 | C 2013-12 (software version from 01.04) |  |
| emco-winnc-sinumerik810-tc | `EMCO-WinNC-Sinumerik-810-820-T-13.70` | EMCO WinNC SINUMERIK 810/820 T Software Description, Ref.No. EN 1804 | I 2003-10 (software version from 13.70) |  |
| fadal-cnc88 | `Fadal-UM-2003-S01-Summary` | Fadal User Manual, Section 1: Summary | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S02-M-Functions` | Fadal User Manual, Section 2: M Functions | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S03-G-Codes` | Fadal User Manual, Section 3: G Codes | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S04-Fixed-Cycles` | Fadal User Manual, Section 4: Fixed Cycles | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S05-Subroutines` | Fadal User Manual, Section 5: Subroutines & Subprograms | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S06-Fixed-Subroutines` | Fadal User Manual, Section 6: Fixed Subroutines | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S08-Commands` | Fadal User Manual, Section 8: Commands | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S09-CRC` | Fadal User Manual, Section 9: Cutter Radius Compensation | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S10-Error-Messages` | Fadal User Manual, Section 10: Error Messages | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S11-Coordinate-Systems` | Fadal User Manual, Section 11: Coordinate Systems | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S12-Rotary-Axes` | Fadal User Manual, Section 12: Rotary Axes | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S13-Interpolation` | Fadal User Manual, Section 13: Interpolation | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S15-Touch-Probes` | Fadal User Manual, Section 15: Touch Probes | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S18-Macros` | Fadal User Manual, Section 18: Macros | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S19-Miscellaneous` | Fadal User Manual, Section 19: Miscellaneous | April 2003 | one section of the Fadal User Manual; no part number printed |
| fadal-cnc88 | `Fadal-UM-2003-S21-Formats` | Fadal User Manual, Section 21: Formats | April 2003 | one section of the Fadal User Manual; no part number printed |
| fanuc-0i-ma | `B-63514C/01` | BEIJING-FANUC 0i-MA Operator's Manual (Chinese edition) B-63514C/01 | 01 | Chinese-language manual |
| fanuc-15i-mb | `B-63784EN-01` | FANUC Series 15i-MB / 150i-MB Operator's Manual (Programming) B-63784EN/01 | 01 |  |
| fanuc-16i-18i-mb | `GFZ-63534EN-02` | GE Fanuc Series 16i/160i/160is-MB, 18i/180i/180is-MB5, 18i/180i/180is-MB Operator's Manual GFZ-63534EN/02 | 02, June 2002 |  |
| fanuc-16i-18i-tb | `GFZ-63524EN-01` | GE Fanuc Series 16i-TB, 18i-TB, 160i-TB, 180i-TB Operator's Manual GFZ-63524EN/01 | 01, June 2002 |  |
| fanuc-20-ta | `B-62204E/02` | GE Fanuc Series 20-TA Operator's Manual GFZ-62204E/02 | 02, December 1994 | scanned copy; title from the cover text in the library's OCR layer |
| fanuc-21i-mb | `GFZ-63614EN-01` | GE Fanuc Series 21i/210i-MB for Machining Center Operator's Manual GFZ-63614EN/01 | 01, July 2001 |  |
| fluidnc | `FluidNC-Supported-Gcodes-wiki` | Supported Gcodes - FluidNC Wiki |  | web page of the FluidNC project wiki, printed to PDF |
| heidenhain-millplus | `MillPlus-V410-V500-PGM-Mill-2001-04` | HEIDENHAIN NUMERIC Programming Manual Milling V410-V420-V500 (MillPlus), Master book, ID 354 115-20 | First edition, 20/04/2001 | the cover does not print the name MillPlus; it is the control of software V410-V500 |
| heidenhain-tnc128 | `819494-26` | HEIDENHAIN TNC 128 User's Manual, Klartext Programming, NC Software 771841-18, ID 819494-26 | 10/2023 |  |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide. Batch 6 rule, for every control here: a subject that starts with a 3 or 4 digit alarm number, or is a bare 3-6 digit number or a coded error number (`NCnnn`, `COR-nnn`, `OP-nn`, `MOT-nn`, `MAR-nnn`, and Mitsubishi program errors `Pnn`/`Pnnn`), or names an alarm or error number (`P/S 034`, `P/S alarm 074`, `alarm-181`, `error-1002`), is held as a bulk-list fact. So is a Fadal Section 10 subject that is the printed text of a message. A note or object that names an alarm or error number (also in a coded form such as `PS0271`, `SV 417` or `error P77`) was reworded to keep the behaviour without the number (counted in a).

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| doosan-puma-tt-31i | 147 | 0 | 147 |
| dynapath-delta | 45 | 0 | 45 |
| emco-winnc-sinumerik-operate-mc | 83 | 0 | 83 |
| emco-winnc-sinumerik810-tc | 0 | 0 | 0 |
| fadal-cnc88 | 53 | 0 | 53 |
| fanuc-0i-ma | 10 | 0 | 10 |
| fanuc-15i-mb | 20 | 0 | 20 |
| fanuc-16i-18i-mb | 298 | 0 | 298 |
| fanuc-16i-18i-tb | 200 | 0 | 200 |
| fanuc-20-ta | 15 | 0 | 15 |
| fanuc-21i-mb | 173 | 0 | 173 |
| fluidnc | 4 | 4 | 0 |
| heidenhain-millplus | 31 | 0 | 31 |
| heidenhain-tnc128 | 10 | 0 | 10 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_9.rs`).
