# ncfacts full export, batch 5/7: audit

Audit of batch 5 of the full ncfacts export (CamCraftLabs#2): 13 controls, `langmuir-firecontrol`, `mach3`, `mach4`, `makino-edaf`, `masso-g3`, `mazak-eia-iso`, `mazak-eia-iso-lathe`, `mazak-mazatrol`, `mazak-mazatrol-t`, `mitsubishi-m800`, `mitsubishi-m800-lathe`, `miyano-fanuc-lathe`, `okuma-osp-7000l`. The rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-5-held.md`](batch-5-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| langmuir-firecontrol | 54 | 51 | 47 | 0 | 0 | 0 | 3 | 0 | 4 | 0 | 0 | 0 |
| mach3 | 1040 | 910 | 844 | 4 | 10 | 0 | 130 | 0 | 66 | 0 | 0 | 0 |
| mach4 | 707 | 631 | 627 | 1 | 6 | 0 | 76 | 0 | 4 | 0 | 0 | 0 |
| makino-edaf | 1668 | 1518 | 1496 | 20 | 4 | 0 | 150 | 3 | 19 | 0 | 0 | 0 |
| masso-g3 | 449 | 378 | 337 | 6 | 1 | 0 | 71 | 23 | 18 | 0 | 0 | 0 |
| mazak-eia-iso | 2245 | 2063 | 1931 | 4 | 8 | 0 | 182 | 2 | 130 | 0 | 0 | 0 |
| mazak-eia-iso-lathe | 1795 | 1671 | 1541 | 11 | 14 | 0 | 124 | 44 | 86 | 0 | 0 | 0 |
| mazak-mazatrol | 1443 | 1233 | 1153 | 15 | 9 | 0 | 210 | 51 | 29 | 0 | 0 | 0 |
| mazak-mazatrol-t | 233 | 215 | 212 | 3 | 1 | 0 | 18 | 0 | 3 | 0 | 0 | 0 |
| mitsubishi-m800 | 3371 | 2599 | 2258 | 14 | 15 | 0 | 772 | 0 | 341 | 0 | 0 | 0 |
| mitsubishi-m800-lathe | 2363 | 1890 | 1635 | 8 | 22 | 0 | 473 | 0 | 255 | 0 | 0 | 0 |
| miyano-fanuc-lathe | 2157 | 1823 | 1745 | 5 | 1 | 0 | 334 | 0 | 78 | 0 | 0 | 0 |
| okuma-osp-7000l | 494 | 445 | 437 | 1 | 2 | 0 | 49 | 0 | 8 | 0 | 0 | 0 |
| **total** | **18019** | **15427** | **14263** | **92** | **93** | **0** | **2592** | **123** | **1041** | **0** | **0** | **0** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| langmuir-firecontrol | 0 | 0 | 0 | 0 | 0 | 0 |
| mach3 | 14 | 4 | 10 | 4 | 10 | 0 |
| mach4 | 7 | 1 | 6 | 1 | 6 | 0 |
| makino-edaf | 24 | 20 | 4 | 20 | 4 | 0 |
| masso-g3 | 7 | 6 | 1 | 6 | 1 | 0 |
| mazak-eia-iso | 12 | 4 | 8 | 4 | 8 | 0 |
| mazak-eia-iso-lathe | 23 | 11 | 14 | 11 | 14 | 0 |
| mazak-mazatrol | 24 | 15 | 9 | 15 | 9 | 0 |
| mazak-mazatrol-t | 4 | 3 | 1 | 3 | 1 | 0 |
| mitsubishi-m800 | 28 | 14 | 15 | 14 | 15 | 0 |
| mitsubishi-m800-lathe | 29 | 8 | 22 | 8 | 22 | 0 |
| miyano-fanuc-lathe | 6 | 5 | 1 | 5 | 1 | 0 |
| okuma-osp-7000l | 3 | 1 | 2 | 1 | 2 | 0 |

Most flagged fields were address-letter lists (Mach4, Mazak, Mitsubishi and Miyano canned cycles and G-code formats), Mach3 macro axis-index lists, Makino graphics colour and line-style code tables, and Mazatrol program-column headers. Unordered address lists were sorted alphabetically (in reverse where the manual's list was already alphabetical); code tables are written as name-to-number pairs; long ordered word lists and column headers are given as a count with the first and last names; macro argument maps are written as ranges. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped: none.

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| makino-edaf | Makino Instruction Manual: Custom Macro 4GF1-NCO02-9404(E) | `#5501-#5506` | 1 | is_a | Makino die-sinking EDM automatic reference-electrode measurement (G85/G86 and the variables they write); built-in measuring cycle, dropped as a whole subject |
| makino-edaf | Makino Instruction Manual: Custom Macro 4GF1-NCO02-9404(E) | `G85` | 1 | note | Makino die-sinking EDM automatic reference-electrode measurement (G85/G86 and the variables they write); built-in measuring cycle, dropped as a whole subject |
| makino-edaf | Makino Instruction Manual: Custom Macro 4GF1-NCO02-9404(E) | `G86` | 1 | note | Makino die-sinking EDM automatic reference-electrode measurement (G85/G86 and the variables they write); built-in measuring cycle, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Auto Tool Zero` | 2 | note | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| masso-g3 | MASSO Documentation (masso.com.au) | `Center Probing Cycle` | 1 | note | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Corner Probing Cycles` | 2 | note | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Enable Auto Tool Zero` | 1 | parameter_controls | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| masso-g3 | MASSO Documentation (masso.com.au) | `G38.7` | 4 | alarm_if, is_a, takes_word | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Only Auto Tool Zero When Manually Requested` | 2 | parameter_controls | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| masso-g3 | MASSO Documentation (masso.com.au) | `Probe Diameter` | 1 | note | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Probing` | 3 | alarm_if, note | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Save probed data to file` | 1 | conflicts_with | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Side of Part Probe Cycles` | 1 | note | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| masso-g3 | MASSO Documentation (masso.com.au) | `Tool Setter X & Y Position` | 1 | note | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| masso-g3 | MASSO Documentation (masso.com.au) | `Tool setter air blast time (ms)` | 1 | parameter_controls | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| masso-g3 | MASSO Documentation (masso.com.au) | `Top of Part Probing Cycle` | 1 | note | MASSO interactive probing cycles (top/side/corner/centre of part, probe diameter, probed-data file); built-in workpiece measuring cycles, dropped as a whole subject |
| mazak-eia-iso | Mazak Programming Manual for MAZATROL MATRIX (for Machining Centers) EIA/ISO Program H740PB0041E | `G136` | 1 | is_a | Mazak workpiece/coordinate measurement macro; measuring cycle |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 A` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 D` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 I` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 K` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 L` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 P` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 Q` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 R` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36 T` | 1 | word_meaning | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36.5` | 8 | alarm_if, in_modal_group, is_a, takes_word | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37.5` | 5 | in_modal_group, is_a, note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `CAL` | 2 | is_a, note | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `L1` | 1 | parameter_controls | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `L2` | 1 | parameter_controls | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `L3` | 1 | parameter_controls | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `L4` | 1 | parameter_controls | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `L5` | 1 | parameter_controls | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `MMS` | 23 | conflicts_with, is_a, note, takes_word | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `MMS K` | 1 | word_meaning | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `MMS NOM-φ` | 1 | word_meaning | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `MMS PTN` | 1 | word_meaning | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `MMS TOOL` | 1 | word_meaning | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `MMS U. SKIP` | 1 | word_meaning | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `X-FACE` | 3 | is_a, note | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `X-GRV` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `X-STP` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `XY-BOS` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `XY-HOL` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `XYthCNR` | 2 | is_a, note | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `Y-FACE` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `Y-GRV` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `Y-STP` | 1 | is_a | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `Z-FACE` | 2 | is_a, note | Mazatrol MMS automatic workpiece measuring unit (touch-sensor probing patterns, feeler calibration); built-in measuring cycle, dropped as a whole subject |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| masso-g3 | MASSO Documentation (masso.com.au) | `M06` | note | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| masso-g3 | MASSO Documentation (masso.com.au) | `M06` | note | MASSO Auto Tool Zero tool-setter measuring cycle (tool length measurement on the tool setter); built-in tool-setting probe cycle, dropped as a whole subject (as the Haas lathe tool probe, batch 3) |
| mazak-eia-iso | Mazak Programming Manual for MAZATROL MATRIX (for Machining Centers) EIA/ISO Program H740PB0041E | `G65 P9998` | note | Mazak MEASURE MACRO option (measuring-macro call); measuring cycle |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | is_a | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | in_modal_group | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | alarm_if | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | is_a | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | takes_word | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | same_block | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | alarm_if | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | alarm_if | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | takes_word | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G36` | is_a | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37` | is_a | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37` | in_modal_group | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37` | is_a | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37` | note | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-eia-iso-lathe | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E | `G37` | is_a | Mazak T32-mode in-process measurement (G36/G37 and G36.5/G37.5 measurement preparation and calculation with tolerance and offset update); built-in measuring cycle, dropped as a whole |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `SUB PRO WORK No.` | word_meaning | Mazak MEASURE MACRO option (measuring-macro call); measuring cycle |
| mazak-mazatrol | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E | `G420` | note | Mazatrol MMS workpiece measuring sequence (pattern and axis fields, patterns 1-13 including CAL); built-in measuring cycle under the three-digit G-format subject, dropped as one fact |

Dropped by subject (built-in measuring cycles): the Mazatrol MMS workpiece measuring unit with its patterns, feeler calibration CAL and parameters L1-L5, and the one G420 note that lists the MMS sequence fields under the three-digit G-format subject; the Mazak lathe T32-mode in-process measurement (G36/G37 with qualifier t32-mode, G36.5/G37.5 and the G36 measurement words); the Mazak MC G136 measurement macro; the MASSO interactive probing cycles (top, side, corner and centre of part, probe diameter, probed-data file, G38.7 centre probing cycle) and the MASSO Auto Tool Zero tool-setter cycle with its settings (as the Haas lathe tool probe in batch 3); and the Makino die-sinking EDM reference-electrode measurement G85/G86 with the variables #5501-#5506. Single facts dropped: two Mazak facts about the MEASURE MACRO option and two MASSO M06 notes about measuring on the tool setter. No whole source was dropped: the batch has no probing or measuring manual, no probing macro package and no post-processor or CAM source. Kept on purpose as control behaviour: the skip and probe G-codes (Mach3/Mach4 G31 and G31.1-G31.3, Mazak and Mitsubishi G31 and multi-step skip, MASSO G38.2 and G38.6 digitizing), the automatic tool length/offset G-codes G36/G37 of Mazak (standard mode and the MC G37 with its parameters) and of Mitsubishi, the Mazak G65 P9998 WPC-writing call, MASSO touch-probe tool interlocks, plasma torch touch-off and height control (MASSO G200, Langmuir THC), the Mazatrol G303 F measurement flag (unit metadata of a called sub-program, not a cycle), and the Makino fine-hole EDM model G137 O8021 and macros O9010/O9020/O9600, whose electrode length check is part of the EDM process, not a workpiece or tool probing cycle.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_5.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| langmuir-firecontrol | 3 |
| mach3 | 130 |
| mach4 | 76 |
| makino-edaf | 150 |
| masso-g3 | 71 |
| mazak-eia-iso | 182 |
| mazak-eia-iso-lathe | 124 |
| mazak-mazatrol | 210 |
| mazak-mazatrol-t | 18 |
| mitsubishi-m800 | 772 |
| mitsubishi-m800-lathe | 473 |
| miyano-fanuc-lathe | 334 |
| okuma-osp-7000l | 49 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan found no local paths, hosts, e-mail addresses, personal names or library terms in the exported fields of this batch; source titles omit the author names printed on the Mach3 manuals.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| langmuir-firecontrol | `Langmuir-FireControl-Guide` | Langmuir Systems: CUT with FireControl Software Guide for CrossFire | last updated Dec 16, 2020 | web page; `pdf_page` is the page of a printed copy of the web page |
| langmuir-firecontrol | `Langmuir-LS-THC-Guide` | Langmuir Systems: LS-THC Torch Height Controller Guide (CrossFire PRO) | last updated September 10, 2020 | web page; `pdf_page` is the page of a printed copy of the web page |
| mach3 | `Mach3-V3-Macro-Prog-Ref-0.23` | Mach3 Version 3.x Macro Programmers Reference Manual | Draft Revision 0.23, August 22, 2010 | for Mach3 v3 versions through 3.43.19 |
| mach3 | `Mach3Mill-1.84` | Using Mach3Mill: a user's guide to installation, configuration and operation (ArtSoft) | Release 1.84 |  |
| mach3 | `Mach3Turn-1.84` | Using Mach3Turn: a user's guide to installation, configuration and operation (ArtSoft) | Release 1.84 |  |
| mach4 | `Mach4-Lathe-GCode-Manual-2014` | Mach4 CNC Controller Lathe Programming Guide (Newfangled Solutions) | Version 1.0, 2014 |  |
| mach4 | `Mach4-Mill-GCode-Programming-2018` | Mach4 CNC Controller Mill Programming Guide (Newfangled Solutions) | Version 1.1, Build 3775 |  |
| makino-edaf | `30ED-HFX01-1206E` | Makino Sinker EDM Instruction Manual: Fine Hole Machining by Pipe Electrode 30ED-HFX01-1206(E) |  | no edition printed on the title page |
| makino-edaf | `4GF1-NCO02-9404E` | Makino Instruction Manual: Custom Macro 4GF1-NCO02-9404(E) |  | no edition printed on the title page |
| makino-edaf | `Makino-EDAF-FHM-Rev002-2021-12-21` | Makino Sinker EDM Fine Hole Machining (EDAF2/3) | Rev .002, 12/21/2021 | no part number printed |
| masso-g3 | `Masso-G3-Docs-v6.004` | MASSO Documentation (masso.com.au) | v6.004, 17 November 2026 |  |
| mazak-eia-iso | `Matrix-EIA-ISO-MC` | Mazak Programming Manual for MAZATROL MATRIX (for Machining Centers) EIA/ISO Program H740PB0041E |  | no edition printed on the title page |
| mazak-eia-iso-lathe | `C734PBT018E` | Mazak Programming Manual for All MAZATROL Turning CNC (including T-Plus), MAZATROL FUSION 640T NEXUS, EIA/ISO Programming C734PBT018E |  | no edition printed on the title page |
| mazak-mazatrol | `H735PG0019E-Fusion640M-Mazatrol` | Mazak Programming Manual for MAZATROL FUSION 640M / 640M 5X / 640M NEXUS, MAZATROL Programming H735PG0019E |  | no edition printed on the title page |
| mazak-mazatrol-t | `Mazatrol-CAM-T2-T3-Primer` | Mazak Programming Manual for M/4Z/4IC: MAZATROL CAM T-2 & T-3 Primer |  | scanned; title from the cover, no part number or edition legible |
| mitsubishi-m800 | `IB-1501480-A-M2M0-2017-03` | Mitsubishi Electric M800/M80 Series Programming Manual (M2/M0 Format) IB-1501480 | A, 2017-03 |  |
| mitsubishi-m800 | `IB-1501621-M-MC-2026-09` | Mitsubishi Electric M800V/M80V Series Programming Manual (Machining Center System) IB-1501621/IB-1501622(ENG) | M, 2026-09 | volumes 1/2 and 2/2 bound in one file; `pdf_page` counts through both |
| mitsubishi-m800-lathe | `IB-1501275-U-Lathe-2025-01` | Mitsubishi Electric M800/M80/E80/C80 Series Programming Manual (Lathe System) IB-1501275/IB-1501276(ENG) | U, 2025-01 | volumes 1/2 and 2/2 bound in one file; `pdf_page` counts through both |
| miyano-fanuc-lathe | `Miyano-BND-51SY2-0iTD-IM-E` | Citizen Machinery Miyano BND-51SY2 (FANUC 0i-TD) Instruction Manual | No.2 (15.10) | no part number printed |
| miyano-fanuc-lathe | `Miyano-LX-BND-Programmierung-Nr2-2003-03` | Miyano LX-06/08 Series BND-51S2/51C2/51SY (FANUC 21i-TB / 18i-TB) manual, chapter 7 Programmierung | Nr. 2 (03.03) | German-language chapter; no part number printed |
| okuma-osp-7000l | `NUMAC-OSP7000L-Basic-Prog-1998` | NUMAC Machinery Sdn. Bhd.: CNC Lathe Basic Programming Guide, Okuma OSP-7000L/OSP-700L (Training Manual - Lathe) | December 1998 | scanned distributor training manual; no part number printed |
| okuma-osp-7000l | `YorkTech-CNC501-Okuma-Lathe` | York Technical College: CNC 501 Programming and Operation of Lathes (Okuma OSP) |  | college course manual; no part number or edition printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide.

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| langmuir-firecontrol | 4 | 0 | 4 |
| mach3 | 66 | 0 | 66 |
| mach4 | 4 | 0 | 4 |
| makino-edaf | 19 | 0 | 19 |
| masso-g3 | 18 | 0 | 18 |
| mazak-eia-iso | 130 | 0 | 130 |
| mazak-eia-iso-lathe | 86 | 0 | 86 |
| mazak-mazatrol | 29 | 0 | 29 |
| mazak-mazatrol-t | 3 | 0 | 3 |
| mitsubishi-m800 | 341 | 0 | 341 |
| mitsubishi-m800-lathe | 255 | 0 | 255 |
| miyano-fanuc-lathe | 78 | 0 | 78 |
| okuma-osp-7000l | 8 | 0 | 8 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_5.rs`).
