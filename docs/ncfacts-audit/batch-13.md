# ncfacts export of the later knowledge-graph batches, batch 13: audit

Audit of batch 13 (CamCraftLabs#539), 15 controls: `anilam-3300m`, `anilam-5300m`, `anilam-6000i`, `emco-emcotronic-tm02`, `emco-f1-cnc`, `emco-winnc-emcotronic-mc`, `emco-winnc-fagor8055-mc`, `emco-winnc-fagor8055-tc`, `emco-winnc-fanuc31i-tb`, `emco-winnc-sinumerik-operate-tc`, `fanuc-16i-18i-ta`, `fanuc-21i-ma`, `mazak-integrex-matrix`, `prototrak`, `weihong-ncstudio`. Batches are numbered after batches 1-11. The rules are the ones of batches 1-11, with the fixes of their reviews ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`batch-11.md`](batch-11.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held facts and earlier lines that left `data/` are in [`batch-13-held.md`](batch-13-held.md).

## Summary

| control | extracted | verified=yes | exported | of which unchanged | of which new | of which restated rule claims | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate | dropped at an earlier review |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| anilam-3300m | 571 | 472 | 470 | 0 | 470 | 0 | 99 | 0 | 2 | 0 | 0 | 0 | 0 |
| anilam-5300m | 1112 | 936 | 931 | 0 | 931 | 0 | 176 | 0 | 4 | 0 | 0 | 1 | 0 |
| anilam-6000i | 1376 | 1248 | 1019 | 0 | 1019 | 0 | 128 | 214 | 15 | 0 | 0 | 0 | 0 |
| emco-emcotronic-tm02 | 1260 | 905 | 785 | 0 | 785 | 0 | 355 | 0 | 120 | 0 | 0 | 0 | 0 |
| emco-f1-cnc | 340 | 270 | 259 | 0 | 259 | 0 | 70 | 0 | 11 | 0 | 0 | 0 | 0 |
| emco-winnc-emcotronic-mc | 751 | 490 | 404 | 0 | 404 | 0 | 261 | 0 | 86 | 0 | 0 | 0 | 0 |
| emco-winnc-fagor8055-mc | 366 | 330 | 330 | 0 | 330 | 0 | 36 | 0 | 0 | 0 | 0 | 0 | 0 |
| emco-winnc-fagor8055-tc | 418 | 314 | 314 | 0 | 314 | 0 | 104 | 0 | 0 | 0 | 0 | 0 | 0 |
| emco-winnc-fanuc31i-tb | 2482 | 1966 | 1964 | 0 | 1964 | 0 | 516 | 0 | 2 | 0 | 0 | 0 | 0 |
| emco-winnc-sinumerik-operate-tc | 2058 | 1605 | 1586 | 0 | 1586 | 0 | 453 | 0 | 0 | 0 | 0 | 19 | 0 |
| fanuc-16i-18i-ta | 737 | 651 | 621 | 0 | 621 | 0 | 86 | 0 | 29 | 0 | 0 | 1 | 0 |
| fanuc-21i-ma | 2290 | 1777 | 1745 | 0 | 1745 | 0 | 513 | 0 | 32 | 0 | 0 | 0 | 0 |
| mazak-integrex-matrix | 698 | 566 | 561 | 0 | 561 | 0 | 132 | 2 | 3 | 0 | 0 | 0 | 0 |
| prototrak | 1209 | 1114 | 1085 | 378 | 707 | 0 | 95 | 19 | 10 | 0 | 0 | 0 | 0 |
| weihong-ncstudio | 601 | 527 | 524 | 0 | 524 | 0 | 74 | 0 | 3 | 0 | 0 | 0 | 0 |
| **total** | **16269** | **13171** | **12598** | **378** | **12220** | **0** | **3098** | **235** | **317** | **0** | **0** | **21** | **0** |

Each control was exported again in full. A fact that the knowledge graph holds unchanged since its last export keeps its committed line (*unchanged*), so the rewordings and drops of the earlier reviews stay. All other facts went through sections a to g as *new*. *Restated rule claims* are lines that were written from the hand-written nc-lint rules (CamCraftLabs#8 and #125), not from the graph; they stay.

## a. Wording (no copied text)

A run of **8 or more consecutive words** of `note` or `object` that also occurs on the cited page (PDF: the page and its neighbours; web sources: the whole document) flags a new fact. Flagged fields, and fields that named an alarm number, were rewritten in our own words.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| anilam-3300m | 0 | 0 | 0 | 0 | 0 | 0 |
| anilam-5300m | 1 | 1 | 0 | 1 | 0 | 0 |
| anilam-6000i | 42 | 34 | 8 | 34 | 8 | 0 |
| emco-emcotronic-tm02 | 29 | 26 | 7 | 26 | 7 | 0 |
| emco-f1-cnc | 2 | 1 | 1 | 1 | 1 | 0 |
| emco-winnc-emcotronic-mc | 15 | 15 | 0 | 15 | 0 | 0 |
| emco-winnc-fagor8055-mc | 0 | 0 | 0 | 0 | 0 | 0 |
| emco-winnc-fagor8055-tc | 0 | 0 | 0 | 0 | 0 | 0 |
| emco-winnc-fanuc31i-tb | 12 | 9 | 3 | 9 | 3 | 0 |
| emco-winnc-sinumerik-operate-tc | 19 | 17 | 2 | 17 | 2 | 0 |
| fanuc-16i-18i-ta | 14 | 10 | 4 | 10 | 4 | 0 |
| fanuc-21i-ma | 9 | 9 | 1 | 9 | 1 | 0 |
| mazak-integrex-matrix | 13 | 6 | 7 | 6 | 7 | 0 |
| prototrak | 33 | 27 | 6 | 27 | 6 | 0 |
| weihong-ncstudio | 4 | 1 | 3 | 1 | 3 | 0 |

Most flagged fields repeated a manual sentence, a parameter list or an example block, or named an alarm number. They were reworded; lists and example blocks became the set of words they use, and alarm numbers were removed.

Re-check of the 12220 new lines: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or other CAM post processors, no probing-macro code and no measuring-cycle sources. A probing or measuring cycle is dropped by subject. The controls' own probe and skip G-codes are control behaviour and stay.

Built-in measuring was dropped by subject: the Anilam 6000i spindle probe and tool probe canned cycles with their parameters, the ProtoTRAK RMX part probing events and measure routines, and the Mazak Matrix parameters of workpiece measurement and measurement-data printout. Kept as control behaviour: the plain probe move and probe-select codes, the automatic tool length measurement codes, tool presetter position settings, manual tool calibration, and a machine builder's tapping and bar-feeder sub-program interfaces (no macro code).

New drops of this export:

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140` | 13 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 A` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 B` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 D` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 E` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 H` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 Q` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G140 V` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G141` | 10 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142` | 16 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142 A` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142 D` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142 E` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142 H` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142 Q` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G142 V` | 1 | word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G143` | 13 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G144` | 15 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G145` | 14 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G146` | 8 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G147` | 23 | conflicts_with, is_a, note, takes_word, word_meaning | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G150` | 10 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G150 E` | 1 | limit | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G151` | 25 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G151 D` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G151 E` | 1 | limit | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G152` | 14 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G153` | 10 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `G154` | 16 | is_a, note, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `spindle probe cycles` | 4 | note | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `spindle probe parameters` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `tool and spindle probing` | 2 | conflicts_with, note | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `tool probe` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| anilam-6000i | Anilam 6000i CNC User's Manual, P/N 627 785-22 | `tool probe cycles` | 3 | note | built-in measuring cycle or probing routine, dropped as a whole |
| mazak-integrex-matrix | Mazak Programming Classbook for Integrex Mk IV Matrix, C740PT0001E | `F112` | 1 | parameter_controls | setting of built-in workpiece measurement, dropped with the cycle |
| mazak-integrex-matrix | Mazak Programming Classbook for Integrex Mk IV Matrix, C740PT0001E | `F80` | 1 | parameter_controls | setting of built-in workpiece measurement, dropped with the cycle |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `CIRC CTR/MEASURE` | 1 | is_a | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `LINE CTR/MEASURE` | 1 | is_a | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `PROBE AT END OF THIS EVENT` | 2 | requires_word, takes_word | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `PROBE MODE` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probe DRO` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probe option` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing (Bolt Circle)` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing (Circular Pocket/Hole)` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing (Face Mill)` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing (Island/Boss)` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing (Pocket)` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing (Rectangular Pocket)` | 1 | note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Part Probing in Run Mode` | 4 | conflicts_with, note | built-in measuring cycle or probing routine, dropped as a whole |
| prototrak | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | `Service Code 610` | 2 | note, parameter_controls | built-in measuring cycle or probing routine, dropped as a whole |

## c. Unverified

Every fact with `verified` other than `yes` was dropped, as in batches 1-11. This includes the value `fixed` (a fact that the checker corrected).

## d. Private data

All new text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, library names and ids, and long hashes. No hit remained.

Source ids are replaced by the public title and part number. Sources of the new lines:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| anilam-3300m | `3300M-FR-Notice` | Anilam CNC 3300M, Notice Programmation et de Fonctionnement, P/N 70000412 | 1999-02 | French manual |
| anilam-5300m | `70000409` | Anilam CNC 5300, Notice de programation et d'utilisation, P/N 70000409A | 2000-01 | French manual |
| anilam-6000i | `627785-22` | Anilam 6000i CNC User's Manual, P/N 627 785-22 | 2009-11 |  |
| emco-emcotronic-tm02 | `EMCO-TM02-Milling-part1` | EMCOTRONIC TM 02 Milling, Programming Instruction, Ref.No. EN7 766 | 91-4 | scanned manual, read by OCR; first of two files |
| emco-emcotronic-tm02 | `EMCO-TM02-Milling-part2` | EMCOTRONIC TM 02 Milling, Programming Instruction, Ref.No. EN7 766 | 91-4 | scanned manual, read by OCR; second of two files |
| emco-f1-cnc | `EMCO-F1-CNC-Basic-1984` | EMCO F1-CNC Basic |  | scanned manual, read by OCR; no part number or edition printed on the cover |
| emco-winnc-emcotronic-mc | `EMCO-WinNC-Emcotronic-M2` | EMCO WinNC EMCOTRONIC M2 Software description, Ref.No. EN 1800 | G 1996-10 | scanned manual, read by OCR |
| emco-winnc-fagor8055-mc | `EMCO-WinNC-Fagor8055MC-A` | EMCO WinNC Fagor 8055 MC Milling Software Description, Ref.No. EN 1818 | A 2005-03 |  |
| emco-winnc-fagor8055-tc | `EMCO-WinNC-Fagor8055TC-A` | EMCO WinNC Fagor 8055 TC Turning Software Description, Ref.No. EN 1819 | A 2004-10 |  |
| emco-winnc-fanuc31i-tb | `EMCO-WinNC-Fanuc31i-Turn-1847` | EMCO WinNC for Fanuc 31i Turn Software description, Ref.No. EN 1847 | C 2016-02 |  |
| emco-winnc-sinumerik-operate-tc | `EMCO-WinNC-Sinumerik-Operate-Turn-1849` | EMCO WinNC for Sinumerik Operate Turn Software description, Ref.No. EN 1849 | C 2013-12 |  |
| fanuc-16i-18i-ta | `Concise-Guide-TA-03.01` | FANUC Series 21i/18i/16i - TA Concise guide | 03.01 | a machine builder's concise guide for programmers |
| fanuc-21i-ma | `B-63094FR-01` | GE Fanuc Series 21i/210i - MA Manuel de l'Operateur, B-63094FR/01 | 1998-04 | French manual; first part |
| fanuc-21i-ma | `B-63094FR-01-part2` | GE Fanuc Series 21i/210i - MA Manuel de l'Operateur, B-63094FR/01 | 1998-04 | French manual; second part |
| mazak-integrex-matrix | `C740PT0001E` | Mazak Programming Classbook for Integrex Mk IV Matrix, C740PT0001E | 05/06 | training classbook |
| prototrak | `ProtoTRAK-ELX-26010` | TRAK TRL 1440EX Lathe, ProtoTRAK ELX CNC Safety, Programming, Operating & Care Manual, P/N 26010 | 021120 |  |
| prototrak | `ProtoTRAK-LX3-21210` | TRAK TRL 1840 CSS & ProtoTRAK LX3 Programming, Operating & Care Manual, P/N 21210 | 030700 | scanned manual, read by OCR |
| prototrak | `ProtoTRAK-RMX-31550` | TRAK Machining Centers, ProtoTRAK RMX CNC Safety, Programming, Operating and Care Manual, Document 31550 | 101326 |  |
| weihong-ncstudio | `NcStudio-Programming-R6` | Weihong NcStudio Programming Manual | 6th Edition |  |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Alarm and message lists go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot). For the others they are held and listed by key and page for the owner to decide.

## f. Sources with no public title

None.

## g. Cited pages with no text

None.

## Reproduce

The export scripts read the private knowledge graph and the user's own document library, so they are not in this repository. `cargo test -p ncfacts` checks the committed data (schema, key rules, sort order, duplicates, pinned counts, and the guards of `crates/ncfacts/tests/data_batch_13.rs`).
