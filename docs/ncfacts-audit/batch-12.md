# ncfacts export of the later knowledge-graph batches, batch 12: audit

Audit of batch 12 (CamCraftLabs#539), 15 controls: `agie-agievision`, `flow-flowcut`, `fagor-8055m`, `fagor-8055t`, `fanuc-macro-b`, `grbl`, `grblhal`, `haas-ngc-mill`, `heidenhain-tnc640`, `linuxcnc`, `mach4`, `mitsubishi-m800`, `sinumerik-802d-turn`, `syntec-mill`, `tinyg`. Batches are numbered after batches 1-11. The rules are the ones of batches 1-11, with the fixes of their reviews ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`batch-11.md`](batch-11.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held facts and earlier lines that left `data/` are in [`batch-12-held.md`](batch-12-held.md).

## Summary

| control | extracted | verified=yes | exported | of which unchanged | of which new | of which restated rule claims | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate | dropped at an earlier review |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| agie-agievision | 1362 | 1089 | 857 | 0 | 857 | 0 | 273 | 31 | 194 | 0 | 0 | 0 | 7 |
| flow-flowcut | 95 | 86 | 86 | 0 | 86 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| fagor-8055m | 2375 | 2180 | 1741 | 1702 | 39 | 0 | 195 | 385 | 54 | 0 | 0 | 0 | 0 |
| fagor-8055t | 2259 | 2028 | 1816 | 1793 | 23 | 0 | 231 | 144 | 68 | 0 | 0 | 0 | 0 |
| fanuc-macro-b | 855 | 621 | 565 | 268 | 297 | 0 | 234 | 0 | 56 | 0 | 0 | 0 | 0 |
| grbl | 250 | 235 | 240 | 235 | 0 | 5 | 15 | 0 | 0 | 0 | 0 | 0 | 0 |
| grblhal | 585 | 523 | 524 | 523 | 0 | 1 | 62 | 0 | 0 | 0 | 0 | 0 | 0 |
| haas-ngc-mill | 2700 | 2652 | 2603 | 2600 | 2 | 1 | 48 | 8 | 42 | 0 | 0 | 0 | 0 |
| heidenhain-tnc640 | 8046 | 7664 | 5234 | 5230 | 0 | 4 | 382 | 2331 | 103 | 0 | 0 | 0 | 0 |
| linuxcnc | 1430 | 1326 | 1356 | 1326 | 0 | 30 | 104 | 0 | 0 | 0 | 0 | 0 | 0 |
| mach4 | 707 | 631 | 632 | 627 | 0 | 5 | 76 | 0 | 4 | 0 | 0 | 0 | 0 |
| mitsubishi-m800 | 3954 | 3179 | 2514 | 2258 | 256 | 0 | 775 | 19 | 646 | 0 | 0 | 0 | 0 |
| sinumerik-802d-turn | 1252 | 1012 | 986 | 754 | 232 | 0 | 240 | 0 | 26 | 0 | 0 | 0 | 0 |
| syntec-mill | 2321 | 1863 | 1805 | 1413 | 392 | 0 | 458 | 0 | 58 | 0 | 0 | 0 | 0 |
| tinyg | 302 | 271 | 224 | 221 | 0 | 3 | 31 | 0 | 50 | 0 | 0 | 0 | 0 |
| **total** | **28493** | **25360** | **21183** | **18950** | **2184** | **49** | **3133** | **2918** | **1301** | **0** | **0** | **0** | **7** |

Each control was exported again in full. A fact that the knowledge graph holds unchanged since its last export keeps its committed line (*unchanged*), so the rewordings and drops of the earlier reviews stay. All other facts went through sections a to g as *new*. *Restated rule claims* are lines that were written from the hand-written nc-lint rules (CamCraftLabs#8 and #125), not from the graph; they stay.

## a. Wording (no copied text)

A run of **8 or more consecutive words** of `note` or `object` that also occurs on the cited page (PDF: the page and its neighbours; web sources: the whole document) flags a new fact. Flagged fields, and fields that named an alarm number, were rewritten in our own words.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| agie-agievision | 43 | 10 | 33 | 10 | 33 | 0 |
| flow-flowcut | 2 | 2 | 0 | 2 | 0 | 0 |
| fagor-8055m | 16 | 15 | 1 | 15 | 1 | 0 |
| fagor-8055t | 8 | 0 | 8 | 0 | 8 | 0 |
| fanuc-macro-b | 2 | 2 | 0 | 2 | 0 | 0 |
| grbl | 0 | 0 | 0 | 0 | 0 | 0 |
| grblhal | 0 | 0 | 0 | 0 | 0 | 0 |
| haas-ngc-mill | 0 | 0 | 0 | 1 | 1 | 0 |
| heidenhain-tnc640 | 0 | 0 | 0 | 0 | 0 | 0 |
| linuxcnc | 0 | 0 | 0 | 0 | 0 | 0 |
| mach4 | 0 | 0 | 0 | 0 | 0 | 0 |
| mitsubishi-m800 | 35 | 34 | 1 | 34 | 1 | 0 |
| sinumerik-802d-turn | 4 | 2 | 2 | 2 | 2 | 0 |
| syntec-mill | 4 | 0 | 4 | 0 | 4 | 0 |
| tinyg | 0 | 0 | 0 | 0 | 0 | 0 |

Most flagged fields were ordered lists (cycle words, event names, firmware versions) and texts that named an alarm or program-error number. Lists were written as a count with the first and last name; numbers were removed and the behaviour kept.

A reworded count can be higher than a flagged count: a field can also be reworded by hand when no filter flagged it. In `haas-ngc-mill` this is the one new `M109` `conflicts_with` line, whose extracted text used the probing option's product name.

Re-check of the 2184 new lines: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or other CAM post processors, no probing-macro code and no measuring-cycle sources. A probing or measuring cycle is dropped by subject. The controls' own probe and skip G-codes are control behaviour and stay.

Built-in probing was dropped by subject: the Mitsubishi M800 touch-probe and workpiece installation-error settings, and the Haas probe-populated and probe-calibration variables of the pilot rule. One AGIE fact about post-processor output was dropped. The AGIE multi-touch centring and alignment actions (8040, 8043, 8045, 8046, 8048, 8051, 8083) and the guide offset action 8052 were dropped as measuring cycles; the single-contact touch and edge actions 8042, 8044 and 8047 stay. Kept as control behaviour: Mitsubishi automatic tool length measurement and skip settings, the SINUMERIK 802D drilling and boring cycles, and the FANUC macro executor call rules (no macro code).

Dropped as decided by an earlier export (listed in the audit of that batch): `fagor-8055m` 385, `fagor-8055t` 144, `haas-ngc-mill` 8, `heidenhain-tnc640` 2331.

New drops of this export:

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8040` | 1 | is_a | built-in multi-touch centring or alignment action, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8043` | 2 | word_meaning | built-in centring action of a nose (a corner of two faces), same family and parameter block as the dropped `8040` and `8045`, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8045` | 1 | is_a | built-in multi-touch centring or alignment action, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8046` | 1 | is_a | built-in multi-touch centring or alignment action, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8048` | 1 | is_a | built-in multi-touch centring or alignment action, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8051` | 14 | is_a, takes_word | built-in multi-touch centring or alignment action, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8052` | 1 | is_a | offset of the two AGIEPILOT guides, dropped as a guide measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `8083` | 9 | is_a, takes_word | built-in multi-touch centring or alignment action, dropped as a measuring cycle |
| agie-agievision | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | `CAD/CAM postprocessor output` | 1 | note | post-processor output advice, not control behaviour |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#19101 Stylus sphere dia.` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#19102 Stylus length` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#19103 Sensor over-travel` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8701 Tool length` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8702 Tool Dia` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8703 OFFSET X` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8704 OFFSET Y` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8705 RETURN` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8706 FEED` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8711 TLM L meas axis` | 1 | parameter_controls | axis name of the built-in tool measuring cycle, same parameter block as the dropped `#8701`-`#8706`; dropped as a cycle (review of PR 542). Way back: restore the line from the batch 12 commit before this review |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8712 TLM D meas axis` | 1 | parameter_controls | axis name of the tool diameter measurement, which G37 does not do; same block as the dropped `#8701`-`#8706`; dropped as a cycle (review of PR 542) |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8717 WE measure wk zero` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8718 WE meas. wk coord` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8719 WE meas. ext wk No` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8720 WE mea. wk X-width` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8721 WE mea. wk Y-width` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8722 WE mea. wk Z-width` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8723 WK inst. err comp#` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |
| mitsubishi-m800 | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | `#8724 Sensor T L comp No` | 1 | parameter_controls | touch-probe setting of the built-in workpiece installation / tool measuring cycle, dropped as a cycle |

## c. Unverified

Every fact with `verified` other than `yes` was dropped, as in batches 1-11. This includes the value `fixed` (a fact that the checker corrected).

## d. Private data

All new text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, library names and ids, and long hashes. No hit remained.

Source ids are replaced by the public title and part number. Sources of the new lines:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| agie-agievision | `AGIE-C12.4-Input-Formats-04.2003` | AGIEVISION 2 CUT C12.4 Reference Guide: Description of input formats and functions | 04.2003 | valid from AGIEVISION 2 version 03.04.00 |
| fagor-8055m | `Fagor-8040-55M-Canned-Cycles-Summary` | Fagor 8040/55M Canned Cycle Parameters |  | one-sheet cycle summary; no publisher, edition or part number printed |
| fagor-8055t | `Fagor-8040-55T-Canned-Cycles-Summary` | Fagor 8040/55T Canned Cycle Parameters |  | one-sheet cycle summary; no publisher, edition or part number printed |
| fanuc-macro-b | `B-61803E-1/10` | FANUC Macro Compiler/Macro Executor Programming Manual B-61803E-1/10 | 10 |  |
| flow-flowcut | `FlowCUT-Help` | Flow FlowCUT Online Help and Support |  | controller's online help read as one converted file; pdf_page is the page of that file |
| haas-ngc-mill | `96-8210-RevV-2025-12` | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | Rev V, 2025-12 |  |
| mitsubishi-m800 | `IB-1501623-H` | Mitsubishi Electric M800V/M80V Series Alarm/Parameter Manual IB-1501623(ENG) | H, 2025-04 |  |
| sinumerik-802d-turn | `6FC5698-2AA00-0RP3-cycles` | SINUMERIK 802D / 802D base line Operation and Programming, Turning 6FC5698-2AA00-0RP3 | 11/2003 | cycles chapter of the Chinese-language turning manual; title translated |
| syntec-mill | `Syntec-Macro-Development-2021` | SYNTEC Machine Tool Products - OpenCNC Macro Development Manual | modified 2021-06-02 | export of the maker's online documentation; no part number printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Alarm and message lists go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot). For the others they are held and listed by key and page for the owner to decide.

A subject that is a bare number is held only when the number is an alarm or message number. The AGIE action codes (`8031`) and the FANUC Macro Executor parameter numbers (`9010`) are neither, so their facts are exported.

## f. Sources with no public title

None.

## g. Cited pages with no text

None.

## Reproduce

The export scripts read the private knowledge graph and the user's own document library, so they are not in this repository. `cargo test -p ncfacts` checks the committed data (schema, key rules, sort order, duplicates, pinned counts, and the guards of `crates/ncfacts/tests/data_batch_12.rs`).
