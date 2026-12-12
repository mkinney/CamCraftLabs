# ncfacts full export, batch 8/11: audit

Audit of batch 8 of the full ncfacts export (CamCraftLabs#435: the kg controls that batches 1-7 of CamCraftLabs#2 did not have): 14 controls, `allen-bradley-9series`, `anilam-3000m`, `anilam-4200t`, `anilam-5000m`, `anilam-6000m`, `beckhoff-twincat-cnc`, `bosch-cc100m`, `brother-tc31a`, `brother-tc32b`, `cincinnati-acramatic-2100e`, `deckel-dialog-2101`, `doosan-ezguide-i-lathe`, `doosan-puma-lathe`, `doosan-puma-mx-tt`. The rules are the ones of batches 1-7, with the batch 6 alarm-number rule applied to every control (section e). The base rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-8-held.md`](batch-8-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| allen-bradley-9series | 3301 | 3258 | 3076 | 30 | 10 | 0 | 43 | 72 | 110 | 0 | 0 | 0 |
| anilam-3000m | 1308 | 1115 | 923 | 2 | 2 | 0 | 193 | 191 | 1 | 0 | 0 | 0 |
| anilam-4200t | 737 | 629 | 629 | 1 | 4 | 0 | 108 | 0 | 0 | 0 | 0 | 0 |
| anilam-5000m | 1532 | 1302 | 1090 | 13 | 5 | 0 | 230 | 205 | 7 | 0 | 0 | 0 |
| anilam-6000m | 1145 | 978 | 973 | 24 | 2 | 0 | 167 | 0 | 5 | 0 | 0 | 0 |
| beckhoff-twincat-cnc | 2429 | 2392 | 2315 | 61 | 4 | 0 | 37 | 0 | 77 | 0 | 0 | 0 |
| bosch-cc100m | 1241 | 974 | 820 | 1 | 3 | 0 | 267 | 0 | 154 | 0 | 0 | 0 |
| brother-tc31a | 2329 | 2189 | 1757 | 3 | 4 | 0 | 140 | 314 | 118 | 0 | 0 | 0 |
| brother-tc32b | 773 | 740 | 620 | 3 | 13 | 0 | 33 | 56 | 64 | 0 | 0 | 0 |
| cincinnati-acramatic-2100e | 318 | 280 | 240 | 9 | 4 | 0 | 38 | 40 | 0 | 0 | 0 | 0 |
| deckel-dialog-2101 | 72 | 48 | 48 | 0 | 0 | 0 | 24 | 0 | 0 | 0 | 0 | 0 |
| doosan-ezguide-i-lathe | 49 | 39 | 38 | 0 | 0 | 0 | 10 | 0 | 1 | 0 | 0 | 0 |
| doosan-puma-lathe | 436 | 341 | 341 | 10 | 4 | 0 | 95 | 0 | 0 | 0 | 0 | 0 |
| doosan-puma-mx-tt | 1388 | 830 | 723 | 4 | 3 | 0 | 558 | 0 | 99 | 0 | 0 | 8 |
| **total** | **17058** | **15115** | **13593** | **161** | **58** | **0** | **1943** | **878** | **636** | **0** | **0** | **8** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| allen-bradley-9series | 40 | 30 | 10 | 30 | 10 | 0 |
| anilam-3000m | 4 | 2 | 2 | 2 | 2 | 0 |
| anilam-4200t | 4 | 1 | 4 | 1 | 4 | 0 |
| anilam-5000m | 18 | 13 | 5 | 13 | 5 | 0 |
| anilam-6000m | 26 | 24 | 2 | 24 | 2 | 0 |
| beckhoff-twincat-cnc | 65 | 61 | 4 | 61 | 4 | 0 |
| bosch-cc100m | 4 | 1 | 3 | 1 | 3 | 0 |
| brother-tc31a | 7 | 3 | 4 | 3 | 4 | 0 |
| brother-tc32b | 16 | 3 | 13 | 3 | 13 | 0 |
| cincinnati-acramatic-2100e | 13 | 9 | 4 | 9 | 4 | 0 |
| deckel-dialog-2101 | 0 | 0 | 0 | 0 | 0 | 0 |
| doosan-ezguide-i-lathe | 0 | 0 | 0 | 0 | 0 | 0 |
| doosan-puma-lathe | 14 | 10 | 4 | 10 | 4 | 0 |
| doosan-puma-mx-tt | 7 | 4 | 3 | 4 | 3 | 0 |

Most flagged fields were Beckhoff build-version notes (reworded around the build number), ANILAM pocket-cycle word notes and feedrate defaults, and block-format word lists of the Brother, ANILAM, Bosch and Cincinnati manuals, which are now a word count with an alphabetical set. Fixed execution orders became a count with an unordered set, two-unit heights keep the metric value only, value-code tables are written as name-to-number pairs, and the Brother reducing-step coefficient tables are a count with the first and last value. Five notes named an alarm or error number (one Doosan, two Beckhoff, two Brother TC-32B). They keep the behaviour without the number; the `#3000` note gives only the formula for the number that the program sets. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped: none.

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `#5090` | 2 | is_a | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `#5090-#5094` | 1 | is_a | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `#5091` | 2 | is_a | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `#5092` | 2 | is_a | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `#5093` | 2 | is_a | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `#5094` | 3 | is_a, note | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `G38` | 24 | alarm_if, conflicts_with, in_modal_group, is_a, limit, modal, note, takes_word | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `G38.1` | 21 | alarm_if, conflicts_with, in_modal_group, is_a, limit, modal, note, requires_word, takes_word | built-in workpiece probing cycle (G38 hole probing, G38.1 parallel probing) and its result parameters; dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `BrkWearDet` | 16 | alarm_if, is_a, limit, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb` | 9 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb Boss` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb DistDown` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb DistInX` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb DistInY` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb GaugeDiam` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibPtPrb Top` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibTlPrb` | 7 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CalibTlPrb DistDown` | 1 | limit | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerIn` | 13 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerIn DistDown` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerIn DistSide` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerIn Offset` | 2 | limit, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerIn SearchQuad` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerIn Top` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut` | 9 | is_a, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut DistDown` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut DistSide` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut Offset` | 2 | limit, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut SearchQuad` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut Top` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut X` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut Y` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `CornerOut Z` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `DiaSpecMea` | 15 | is_a, limit, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `EdgeFind` | 2 | is_a, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `EdgeFind Offset` | 1 | limit | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `EdgeFind SearchDir` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutBoss` | 15 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutBoss DistInX` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutBoss Offset` | 2 | limit, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutBoss RepeatMeas` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutBoss Side` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutBoss Top` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutWeb` | 13 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutWeb DistInX` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutWeb Length` | 1 | note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutWeb Offset` | 2 | limit, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `InOutWeb Top` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `LenDiamMea` | 13 | alarm_if, is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `LenDiamMea DistDown` | 1 | limit | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `LenSpecMea` | 8 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `ProbeMove` | 8 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `SkewComp` | 18 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `SkewComp Action` | 4 | alarm_if, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `SkewComp EstAngle` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `probing` | 3 | note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-3000m | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | `spindle-probe-cycles` | 1 | note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G140` | 11 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G141` | 6 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G142` | 15 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G143` | 15 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G144` | 15 | is_a, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G145` | 14 | is_a, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G146` | 10 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147` | 21 | conflicts_with, is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 A` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 B` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 D` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 E` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 H` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 Q0` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 Q1` | 2 | note, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 Q2` | 3 | alarm_if, note, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 S` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G147 V` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G150` | 5 | alarm_if, is_a, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G150 D` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G150 E` | 3 | limit, note, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G151` | 23 | alarm_if, is_a, limit, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G151 D` | 2 | note, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G151 Q` | 2 | note, word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G151 Q0` | 1 | alarm_if | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G151 Q2` | 1 | alarm_if | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G151 T` | 1 | word_meaning | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G152` | 9 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G153` | 11 | is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G153 E` | 2 | limit, note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G154` | 15 | alarm_if, is_a, note, takes_word | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `G154 E` | 2 | limit, note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `probing cycles` | 3 | note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `spindle-probe-cycles` | 2 | note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| anilam-5000m | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | `tool probe cycles` | 2 | note | built-in probing cycle (tool probe and spindle probe cycle chapter); dropped as a whole subject |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G10 L98` | 9 | is_a, limit, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G10 L99` | 19 | is_a, limit, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G120` | 10 | alarm_if, is_a, modal, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G121` | 29 | alarm_if, is_a, modal, note, requires_word, same_block, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G121-G128` | 1 | alarm_if | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G122` | 19 | is_a, modal, note, same_block, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G123` | 20 | is_a, modal, note, same_block, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G124` | 18 | is_a, modal, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G125` | 19 | is_a, modal, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G126` | 17 | is_a, modal, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G127` | 18 | is_a, modal, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G128` | 11 | is_a, modal, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G129` | 27 | alarm_if, is_a, modal, note, requires_word, same_block, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G168` | 13 | cancelled_by, in_modal_group, is_a, limit, modal, note, takes_word, word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `M311` | 1 | is_a | automatic tool length measurement on the tool length detector (tool-setter cycle); dropped as a whole subject, as batch 5 did for MASSO Auto Tool Zero |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `M312` | 1 | is_a | automatic tool length measurement on the tool length detector (tool-setter cycle); dropped as a whole subject, as batch 5 did for MASSO Auto Tool Zero |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `MEASUREMENT FEEDRATE1` | 1 | parameter_controls | automatic tool length measurement on the tool length detector (tool-setter cycle); dropped as a whole subject, as batch 5 did for MASSO Auto Tool Zero |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `MEASURING ALLOWABLE ERROR` | 6 | alarm_if, limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `MEASURING MOTION` | 3 | note, parameter_controls | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `MEASURING SPEED 1` | 5 | limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `MEASURING SPEED 2` | 5 | limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `MEASURING TRAVEL LMT DISTANCE` | 4 | limit, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `PROBE OFFSET VALUE 1` | 5 | limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `PROBE OFFSET VALUE 2` | 5 | limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `PROBE OFFSET VALUE 3` | 5 | limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `PROBE OFFSET VALUE 4` | 5 | limit, note, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `RETURN DISTANCE AFT MEASURNG` | 4 | limit, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `STOP DISTANCE BEFORE MSRING` | 4 | limit, parameter_controls, unit_of | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `TOOL LENGTH MSM DEV INSTALL POSITN` | 1 | parameter_controls | automatic tool length measurement on the tool length detector (tool-setter cycle); dropped as a whole subject, as batch 5 did for MASSO Auto Tool Zero |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `XY POSITION RADIUS SHIFT DIRECTN` | 1 | parameter_controls | automatic tool length measurement on the tool length detector (tool-setter cycle); dropped as a whole subject, as batch 5 did for MASSO Auto Tool Zero |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `automatic tool length measurement` | 9 | alarm_if, note | automatic tool length measurement on the tool length detector (tool-setter cycle); dropped as a whole subject, as batch 5 did for MASSO Auto Tool Zero |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `origin measurement` | 12 | alarm_if, conflicts_with, note | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G10 L98` | 2 | is_a, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G10 L99` | 1 | is_a | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G10 L99 Q` | 1 | word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G120` | 4 | alarm_if, is_a, modal, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G120 X` | 1 | word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G121` | 5 | alarm_if, is_a, note, requires_word, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G121 Q` | 1 | word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G122` | 4 | is_a, note, same_block, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G122 D` | 1 | word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G123` | 3 | is_a, note, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G124` | 3 | is_a, note, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G124 I` | 1 | word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G125` | 2 | is_a, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G126` | 3 | is_a, note, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G127` | 3 | is_a, note, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G128` | 2 | is_a, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G128 Z` | 1 | word_meaning | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G129` | 2 | is_a, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G168` | 4 | conflicts_with, modal, same_block, takes_word | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `G168 Q` | 1 | limit | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `MEASUREMENT TOLERANCE 1` | 1 | parameter_controls | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `MEASURING MOTION` | 1 | parameter_controls | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `MEASURING SPEED 1` | 1 | limit | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `MEASURING SPEED 2` | 1 | limit | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `MEASURING TRAVEL LMT DISTANCE` | 1 | limit | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `RETURN DISTANCE AFT MEASURNG` | 1 | limit | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `STOP DISTANCE BEFORE MSRNG` | 1 | limit | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| brother-tc32b | Brother TC-32B NC Programming Manual | `auto-measurement` | 4 | alarm_if, note | built-in workpiece measuring cycle (automatic measurement chapter); dropped as a whole subject, as batch 1 did for Brother |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_A_ANGLE` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_B_ANGLE` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_DIA_ERR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_INCL_ANG` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_PART_LOC` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_TOOL_ERR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_WIDTH` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_X_ANGLE` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_X_DIA` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_Y_ANGLE` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PRB_Y_DIA` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$PROBE_HIT` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$SIZE_ERROR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$TOL_EXCEEDED` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$TOOL_PRB_LOC` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$TRUE_POS_ERR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$VARIATION` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$X_POS_ERROR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$Y_POS_ERROR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `$Z_POS_ERROR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `FIX_PRB_RRET` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `FIX_PRB_TRAM` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `PRB_APPR_FRT` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `PRB_MEAS_FRT` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `PRB_PRB_CLR` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `PROBE_GH` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `TRAM_SURFACE` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `X_NEG_TIP` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `X_POS_TIP` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `Y_NEG_TIP` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `Y_POS_TIP` | 1 | note | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `[$ANGLE_ERROR]` | 1 | is_a | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `[$MAX_STOCK]` | 1 | is_a | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `[$MIN_STOCK]` | 1 | is_a | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `[$OUT OF TOL]` | 1 | is_a | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `[$PRB_ANGL_ERR]` | 1 | is_a | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `[$PRB_AVG_DIA]` | 1 | is_a | probe-cycle settings and result variables of the built-in probe cycles (G68/G69, G75-G79, G77.1, G51.4/G51.5); dropped as a whole subject |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `D` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `D` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `D` | limit | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `E` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `E` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `F` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `F` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `H` | word_meaning | word meaning inside the G38/G38.1 probing cycles |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `H` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `I` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `J` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `R` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `R` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `X` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| allen-bradley-9series | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | `Y` | word_meaning | G38/G38.1 probing-cycle pages (cycle words and result parameters) |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G41` | conflicts_with | only names a dropped workpiece measuring cycle |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G41` | conflicts_with | only names a dropped workpiece measuring cycle |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G42` | conflicts_with | only names a dropped workpiece measuring cycle |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G42` | conflicts_with | only names a dropped workpiece measuring cycle |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G68` | conflicts_with | only names a dropped workpiece measuring cycle |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G68` | conflicts_with | only names a dropped workpiece measuring cycle |
| brother-tc31a | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | `G69` | cancels | only names a dropped workpiece measuring cycle |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `E` | note | address meaning inside the built-in probe cycles |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `P` | note | address meaning inside the built-in probe cycles |
| cincinnati-acramatic-2100e | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | `Q` | note | address meaning inside the built-in probe cycles |

Dropped by subject and by chapter pages (878 facts): the Allen-Bradley 9/Series G38 hole probing and G38.1 parallel probing cycles with their cycle words and result parameters #5090-#5094; the ANILAM 3000M (three- and four-axis manual) and 5000M tool probe and spindle probe cycles (CalibTlPrb...InOutWeb, G140-G147, G150-G154) with their chapters; the Brother TC-31A and TC-32B automatic workpiece measurement (G120-G129, G168, G10 L98/L99, origin measurement, probe offset values and measuring settings), as batch 1 did for the Brother SPEEDIO and TC-S2D, and the TC-31A automatic tool length measurement on the tool length detector, as batch 5 did for MASSO Auto Tool Zero; the Cincinnati Acramatic 2100E probe-cycle settings and result variables and the three address meanings that exist only inside the probe cycles. No whole source was dropped: the batch has no measuring-cycle manual, no probing macro package and no post-processor or CAM source. Kept on purpose as control behaviour: the skip and probe moves (Allen-Bradley G31-G31.4, ANILAM G31 with M9387 and #1060-#1066, Beckhoff G100/G106/G310 measuring runs with #MEAS and the V.A.MESS/V.A.MOFFS variables, Bosch G75, Brother G131/G132, Doosan G31 P99), the automatic tool offset G-codes (Allen-Bradley G37-G37.4, Doosan G36/G37), the probe radius/length parameters #5095/#5096 and the probing parameters table of the 9/Series (shared with G31 and G37), the Allen-Bradley G26 adaptive depth function, the Brother TC-31A thermal displacement offset and tool breakage detection with their M-codes, and the probe arm/on/off M-codes (Cincinnati M58/M59, Doosan M73/M74, M82/M83).

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_8.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| allen-bradley-9series | 43 |
| anilam-3000m | 193 |
| anilam-4200t | 108 |
| anilam-5000m | 230 |
| anilam-6000m | 167 |
| beckhoff-twincat-cnc | 37 |
| bosch-cc100m | 267 |
| brother-tc31a | 140 |
| brother-tc32b | 33 |
| cincinnati-acramatic-2100e | 38 |
| deckel-dialog-2101 | 24 |
| doosan-ezguide-i-lathe | 10 |
| doosan-puma-lathe | 95 |
| doosan-puma-mx-tt | 558 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan found no local paths, hosts, e-mail addresses, personal names or library terms in the exported fields.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| allen-bradley-9series | `8520-UM513A-EN-P` | Allen-Bradley 9/Series CNC Mill Operation and Programming Manual, Publication 8520-UM513A-EN-P | October 2000 | publication number and date from the back cover |
| anilam-3000m | `70000496F` | ANILAM 3000M CNC Programming and Operations Manual for Two-Axis Systems, P/N 70000496F | 31-July-05 |  |
| anilam-3000m | `70000504I` | ANILAM 3000M CNC Programming and Operations Manual for Three- and Four-Axis Systems, P/N 70000504I | November 2009 |  |
| anilam-4200t | `70000412` | ANILAM Notice Programmation et de Fonctionnement CNC 4200T, P/N 70000412 | 23 février 99 | French-language edition |
| anilam-5000m | `70000508G` | ANILAM 5000M CNC Programming and Operations Manual, P/N 70000508G | 21-January-06 |  |
| anilam-6000m | `70000487G` | ANILAM 6000M CNC Programming and Operations Manual, P/N 70000487G | 17-April-04 |  |
| beckhoff-twincat-cnc | `TF5200-Programming-v1.33` | Beckhoff TwinCAT 3 CNC TF5200 Programming manual | Version 1.33, 5/19/2026 |  |
| bosch-cc100m | `Bosch-CC100M-UM` | Bosch CC 100 M User Handbook, 1070 073 401-104 (89.04) GB | Version 104, 89.04 | scanned; title from the cover and title page |
| brother-tc31a | `Brother-TC-31A-22A-S2A-NC-Programming-Manual-1999` | Brother TC-31A/TC-22A/TC-S2A NC-Programming Manual | 1999-2-04 | scanned; title from the cover, no part number printed |
| brother-tc32b | `Brother-TC-32B-NC-Programming-Manual-2003` | Brother TC-32B NC Programming Manual | 2003/4/21 | no part number printed |
| cincinnati-acramatic-2100e | `91203809-001` | Cincinnati Machine Operating Manual for Arrow E/Dart and Arrow Vertical Machining Centers with Acramatic 2100E CNC Control, Release 3.0, Publication No. 91203809-001 | Edition 3, January 1999 |  |
| deckel-dialog-2101 | `F750-11.79` | Deckel CNC2101 Manuel d'opérateur (Commande paraxiale), F 750 | 11.79 | French-language scanned copy; title from the cover |
| doosan-ezguide-i-lathe | `eZGuide-i-Lathe-2015` | Doosan Infracore EZ Guide-i Programming for Lathe | 2nd Edition, September 2015 | no part number printed |
| doosan-puma-lathe | `PUMA-TC-Prog-rev4-31i` | Doosan Infracore NC Programming for PUMA Turning Centers Equipped with Live Tools, Sub Spindle, Y-Axis (FANUC 0iTD single path, 31i/32i dual path) | Revision 3 | no part number printed; edition as printed on the cover |
| doosan-puma-mx-tt | `MXTTPGE68` | Doosan Infracore Programming Manual PUMA series MX/TT, MXTTPGE68 |  | covers MX2000, MX2500, MX3000 and TT1500, TT1800, TT2000, TT2500 models; no edition printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide. Batch 6 rule, for every control here: a subject that starts with a 3 or 4 digit alarm number, or is a bare 3-6 digit number or a coded error number (`NCnnn`, `COR-nnn`, `OP-nn`, `MOT-nn`, `MAR-nnn`, and Mitsubishi program errors `Pnn`/`Pnnn`), or names an alarm or error number (`P/S alarm 074`, `error-1002`), is held as a bulk-list fact. So is each row of the Bosch CC 100 M error tables (subjects `A14 00`, `A14 01` and `A14D2`, with the data value as qualifier). A note or object that names an alarm or error number was reworded to keep the behaviour without the number (counted in a).

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| allen-bradley-9series | 110 | 0 | 110 |
| anilam-3000m | 1 | 0 | 1 |
| anilam-4200t | 0 | 0 | 0 |
| anilam-5000m | 7 | 0 | 7 |
| anilam-6000m | 5 | 0 | 5 |
| beckhoff-twincat-cnc | 77 | 0 | 77 |
| bosch-cc100m | 154 | 0 | 154 |
| brother-tc31a | 118 | 0 | 118 |
| brother-tc32b | 64 | 0 | 64 |
| cincinnati-acramatic-2100e | 0 | 0 | 0 |
| deckel-dialog-2101 | 0 | 0 | 0 |
| doosan-ezguide-i-lathe | 1 | 0 | 1 |
| doosan-puma-lathe | 0 | 0 | 0 |
| doosan-puma-mx-tt | 99 | 0 | 99 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_8.rs`).
