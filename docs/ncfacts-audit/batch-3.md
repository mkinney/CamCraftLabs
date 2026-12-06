# ncfacts full export, batch 3/7: audit

Audit of batch 3 of the full ncfacts export (CamCraftLabs#2): 13 controls, `fanuc-0id`, `fanuc-0if-lathe`, `fanuc-0md`, `fanuc-15b-cutting`, `fanuc-15b-mc`, `fanuc-30i-lathe`, `fanuc-30i-mc`, `fanuc-macro-b`, `g2core`, `grblhal`, `gsk-218m`, `gsk-980tb`, `haas-classic-lathe`. The rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-3-held.md`](batch-3-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| fanuc-0id | 2881 | 2557 | 2289 | 3 | 4 | 0 | 324 | 0 | 268 | 0 | 0 | 0 |
| fanuc-0if-lathe | 1588 | 1451 | 1350 | 2 | 26 | 0 | 137 | 0 | 101 | 0 | 0 | 0 |
| fanuc-0md | 242 | 227 | 221 | 4 | 0 | 0 | 15 | 0 | 6 | 0 | 0 | 0 |
| fanuc-15b-cutting | 193 | 179 | 178 | 2 | 0 | 0 | 14 | 0 | 1 | 0 | 0 | 0 |
| fanuc-15b-mc | 1271 | 1083 | 1050 | 9 | 3 | 0 | 188 | 0 | 33 | 0 | 0 | 0 |
| fanuc-30i-lathe | 2204 | 1994 | 1927 | 5 | 8 | 0 | 210 | 0 | 67 | 0 | 0 | 0 |
| fanuc-30i-mc | 2337 | 2255 | 2124 | 23 | 13 | 0 | 82 | 0 | 131 | 0 | 0 | 0 |
| fanuc-macro-b | 300 | 290 | 268 | 1 | 1 | 0 | 10 | 0 | 22 | 0 | 0 | 0 |
| g2core | 310 | 267 | 196 | 0 | 0 | 0 | 43 | 0 | 71 | 0 | 0 | 0 |
| grblhal | 585 | 523 | 523 | 2 | 3 | 0 | 62 | 0 | 0 | 0 | 0 | 0 |
| gsk-218m | 629 | 533 | 473 | 13 | 15 | 0 | 96 | 0 | 60 | 0 | 0 | 0 |
| gsk-980tb | 541 | 480 | 403 | 1 | 0 | 0 | 61 | 0 | 77 | 0 | 0 | 0 |
| haas-classic-lathe | 1563 | 1304 | 1282 | 13 | 5 | 0 | 259 | 11 | 11 | 0 | 0 | 0 |
| **total** | **14644** | **13143** | **12284** | **78** | **78** | **0** | **1501** | **11** | **848** | **0** | **0** | **0** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| fanuc-0id | 7 | 3 | 4 | 3 | 4 | 0 |
| fanuc-0if-lathe | 28 | 2 | 26 | 2 | 26 | 0 |
| fanuc-0md | 4 | 4 | 0 | 4 | 0 | 0 |
| fanuc-15b-cutting | 2 | 2 | 0 | 2 | 0 | 0 |
| fanuc-15b-mc | 12 | 9 | 3 | 9 | 3 | 0 |
| fanuc-30i-lathe | 13 | 5 | 8 | 5 | 8 | 0 |
| fanuc-30i-mc | 36 | 23 | 13 | 23 | 13 | 0 |
| fanuc-macro-b | 2 | 1 | 1 | 1 | 1 | 0 |
| g2core | 0 | 0 | 0 | 0 | 0 | 0 |
| grblhal | 5 | 2 | 3 | 2 | 3 | 0 |
| gsk-218m | 28 | 13 | 15 | 13 | 15 | 0 |
| gsk-980tb | 1 | 1 | 0 | 1 | 0 | 0 |
| haas-classic-lathe | 18 | 13 | 5 | 13 | 5 | 0 |

Most flagged fields were address-letter lists of canned cycles (FANUC lathe drilling/tapping cycles, GSK218M pocket and circle milling cycles) and the FANUC/Haas axis-letter order. Unordered address lists were sorted alphabetically; the axis order is written as its three groups (linear X, Y, Z; rotary A, B, C; parallel U, V, W); bit-pattern tables (FANUC 0-MD PMXY and FODIC/LII10) are written as value-to-result pairs; the macro reserved-word lists are grouped by kind and sorted within the group. An internal OCR remark in two FANUC 15-B cutting notes was removed. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped: none.

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| haas-classic-lathe | Haas Lathe Operator's Manual 96-8700 | `tool-probe` | 10 | alarm_if, limit, note | automatic tool-setting probe cycle (tool presetter measuring routine: calibration, probe and broken-tool alarms); dropped as a whole subject |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| haas-classic-lathe | Haas Lathe Operator's Manual 96-8700 | `T0` | alarm_if | alarm of the automatic tool-setting probe cycle (same cycle as subject tool-probe) |

Dropped by subject: the Haas classic lathe automatic tool-setting probe cycle (subject tool-probe: its tip-direction limit, reset rule and its calibration, probe-open, probe-fail and broken-tool alarms) and the one T0 alarm of that cycle. No whole source was dropped: the batch has no probing or measuring manual, no FANUC/OEM probing macro package and no post-processor or CAM source. Kept on purpose as control behaviour: the FANUC built-in skip and measuring G-codes (G31 with P1-P4/P98/P99, G31.1-G31.4, G36/G37 automatic tool offset and tool length measurement with their parameters and the PS0080 alarm), the custom macro B call parameters for the reserved O9000-O9029/O9040-O9049 program numbers (call mechanics, not probing programs), g2core and grblHAL G38.2-G38.5, the grblHAL probe-select built-in macro G65 P5, $TPW and the BLTouch M401/M402 plugin codes, and the Haas lathe G31, M78/M79 skip checks, G211/G212 tool-setting probe G-codes, the M104/M105 probe-arm M-codes and Settings 33, 59, 60 and 64.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_3.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| fanuc-0id | 324 |
| fanuc-0if-lathe | 137 |
| fanuc-0md | 15 |
| fanuc-15b-cutting | 14 |
| fanuc-15b-mc | 188 |
| fanuc-30i-lathe | 210 |
| fanuc-30i-mc | 82 |
| fanuc-macro-b | 10 |
| g2core | 43 |
| grblhal | 62 |
| gsk-218m | 96 |
| gsk-980tb | 61 |
| haas-classic-lathe | 259 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan found no local paths, hosts, e-mail addresses, personal names or library terms in the exported fields of this batch.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| fanuc-0id | `B-64304GE-02` | FANUC Series 0i-MODEL D / 0i Mate-MODEL D Operator's Manual (Common to Lathe System/Machining Center System), German edition (Betriebshandbuch) B-64304GE/02 | 02 | German-language edition |
| fanuc-0if-lathe | `B-64604EN-1/01` | FANUC Series 0i-MODEL F For Lathe System Operator's Manual B-64604EN-1/01 | 01 |  |
| fanuc-0if-lathe | `B-64694EN-1/01` | FANUC Series 0i-MODEL F Plus For Lathe System Operator's Manual B-64694EN-1/01 | 01 |  |
| fanuc-0md | `B-62580EN/01` | FANUC Series 0-MD/0-GSD Parameter Manual B-62580EN/01 | 01 |  |
| fanuc-15b-cutting | `B-62082EN-1` | GE Fanuc Series 15-Model B for Gas, Laser, Plasma Cutting Machines Descriptions Manual GFZ-62082EN-1/01 | 01, March 1997 |  |
| fanuc-15b-mc | `B-62564E` | GE Fanuc Series 15/150-Model B for Machining Center Operator's Manual (Programming) GFZ-62564E/02 | 02, January 1997 |  |
| fanuc-30i-lathe | `B-63944EN-1/02` | FANUC Series 30i/31i/32i-MODEL A For Lathe System User's Manual B-63944EN-1/02 | 02 | also covers 300i/310i/320i, the -s models and 31i-MODEL A5 |
| fanuc-30i-mc | `B-63944EN-2/02` | FANUC Series 30i/31i/32i-MODEL A For Machining Center System User's Manual B-63944EN-2/02 | 02 | also covers 300i/310i/320i, the -s models and 31i-MODEL A5 |
| fanuc-30i-mc | `B-63944EN/02` | FANUC Series 30i/31i/32i-MODEL A Common to Lathe System/Machining Center System User's Manual B-63944EN/02 | 02 | also covers 300i/310i/320i, the -s models and 31i-MODEL A5 |
| fanuc-30i-mc | `B-63950EN/02` | FANUC Series 30i/31i/32i-MODEL A Parameter Manual B-63950EN/02 | 02 | also covers 300i/310i/320i, the -s models and 31i-MODEL A5 |
| fanuc-macro-b | `B-63944EN/02` | FANUC Series 30i/31i/32i-MODEL A Common to Lathe System/Machining Center System User's Manual B-63944EN/02 | 02 | also covers 300i/310i/320i, the -s models and 31i-MODEL A5 |
| fanuc-macro-b | `HA-CustomMacroB` | Hughes Armstrong Middle East: FANUC Custom Macro B Programming Manual |  | distributor training manual; no part number or edition printed |
| g2core | `g2core-wiki-2026-11` | g2core Wiki (github.com/synthetos/g2) |  | web pages, read 2026-11 |
| grblhal | `grblHAL-core-wiki` | grblHAL core Wiki (github.com/grblHAL/core) |  | web pages |
| grblhal | `grblHAL-docs-2026-11` | grblHAL documentation |  | web pages of the grblHAL project, read 2026-11 |
| gsk-218m | `GSK218M-Programming-Operation-Manual` | GSK218M CNC System Programming and Operation Manual (Guangzhou CNC Equipment Co.) |  | Chinese-language manual; no part number or edition on the title page |
| gsk-980tb | `GSK980TB-User-Manual` | GSK980TB Lathe CNC System User Manual (Guangzhou CNC Equipment Co.) |  | Chinese-language manual; no part number or edition on the title page |
| haas-classic-lathe | `96-8700-revY-2009-12` | Haas Lathe Operator's Manual 96-8700 | Rev Y, December 2009 |  |
| haas-classic-lathe | `ES0609-revD-IPS-Lathe` | Haas Intuitive Programming System Walk-Through for Lathes ES0609 | rev D, 4/09 |  |
| haas-classic-lathe | `Haas-Lathe-Programming-Workbook-2005-01` | Haas Lathe Programming Workbook | January 2005 | Haas training workbook; no part number printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide.

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| fanuc-0id | 268 | 0 | 268 |
| fanuc-0if-lathe | 101 | 0 | 101 |
| fanuc-0md | 6 | 0 | 6 |
| fanuc-15b-cutting | 1 | 0 | 1 |
| fanuc-15b-mc | 33 | 0 | 33 |
| fanuc-30i-lathe | 67 | 0 | 67 |
| fanuc-30i-mc | 131 | 0 | 131 |
| fanuc-macro-b | 22 | 0 | 22 |
| g2core | 71 | 0 | 71 |
| grblhal | 5 | 5 | 0 |
| gsk-218m | 60 | 0 | 60 |
| gsk-980tb | 77 | 0 | 77 |
| haas-classic-lathe | 11 | 0 | 11 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_3.rs`).
