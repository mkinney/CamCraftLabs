# ncfacts export of the later knowledge-graph batches, batch 16: audit

Audit of batch 16 (CamCraftLabs#552), 12 controls: `adtech-cnc4340`, `daewoo-fanuc-mc`, `denford-lathe`, `doosan-ezguide-i-mc`, `doosan-fanuc-30-lathe`, `emag-fanuc-lathe`, `emco-emcotronic-m1`, `emco-winnc-sinumerik810-mc`, `emco-winnc-sinumerik840d-mc`, `emco-winnc-sinumerik840d-tc`, `emco-winnc-tnc426-mc`, `fanuc-0i-m`. The rules are the ones of batches 1-15, with the fixes of their reviews ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`batch-15.md`](batch-15.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held facts and earlier lines that left `data/` are in [`batch-16-held.md`](batch-16-held.md).

## Summary

| control | extracted | verified=yes | exported | of which unchanged | of which new | of which restated rule claims | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate | dropped at an earlier review |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| adtech-cnc4340 | 484 | 412 | 403 | 0 | 403 | 0 | 72 | 0 | 9 | 0 | 0 | 0 | 0 |
| daewoo-fanuc-mc | 361 | 289 | 278 | 0 | 278 | 0 | 72 | 0 | 0 | 0 | 0 | 11 | 0 |
| denford-lathe | 146 | 138 | 138 | 0 | 138 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| doosan-ezguide-i-mc | 111 | 85 | 84 | 0 | 84 | 0 | 26 | 0 | 1 | 0 | 0 | 0 | 0 |
| doosan-fanuc-30-lathe | 833 | 717 | 711 | 0 | 711 | 0 | 116 | 0 | 1 | 0 | 0 | 5 | 0 |
| emag-fanuc-lathe | 525 | 356 | 355 | 0 | 355 | 0 | 169 | 0 | 1 | 0 | 0 | 0 | 0 |
| emco-emcotronic-m1 | 1060 | 755 | 628 | 0 | 628 | 0 | 305 | 0 | 127 | 0 | 0 | 0 | 0 |
| emco-winnc-sinumerik810-mc | 718 | 623 | 541 | 0 | 541 | 0 | 95 | 0 | 82 | 0 | 0 | 0 | 0 |
| emco-winnc-sinumerik840d-mc | 1859 | 1562 | 1279 | 0 | 1279 | 0 | 297 | 0 | 283 | 0 | 0 | 0 | 0 |
| emco-winnc-sinumerik840d-tc | 1749 | 1376 | 1112 | 0 | 1112 | 0 | 373 | 0 | 264 | 0 | 0 | 0 | 0 |
| emco-winnc-tnc426-mc | 1346 | 1186 | 1106 | 0 | 1106 | 0 | 160 | 0 | 80 | 0 | 0 | 0 | 0 |
| fanuc-0i-m | 298 | 268 | 266 | 0 | 266 | 0 | 30 | 0 | 2 | 0 | 0 | 0 | 0 |
| **total** | **9490** | **7767** | **6901** | **0** | **6901** | **0** | **1723** | **0** | **850** | **0** | **0** | **16** | **0** |

Each control was exported again in full. A fact that the knowledge graph holds unchanged since its last export keeps its committed line (*unchanged*), so the rewordings and drops of the earlier reviews stay. All other facts went through sections a to g as *new*. *Restated rule claims* are lines that were written from the hand-written nc-lint rules (CamCraftLabs#8 and #125), not from the graph; they stay.

## a. Wording (no copied text)

A run of **8 or more consecutive words** of `note` or `object` that also occurs on the cited page (PDF: the page and its neighbours; web sources: the whole document) flags a new fact. Flagged fields, and fields that named an alarm number, were rewritten in our own words.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| adtech-cnc4340 | 50 | 49 | 34 | 49 | 34 | 0 |
| daewoo-fanuc-mc | 2 | 0 | 2 | 0 | 2 | 0 |
| denford-lathe | 0 | 0 | 0 | 0 | 0 | 0 |
| doosan-ezguide-i-mc | 0 | 0 | 0 | 0 | 0 | 0 |
| doosan-fanuc-30-lathe | 16 | 15 | 1 | 15 | 1 | 0 |
| emag-fanuc-lathe | 1 | 1 | 0 | 1 | 0 | 0 |
| emco-emcotronic-m1 | 16 | 16 | 1 | 16 | 1 | 0 |
| emco-winnc-sinumerik810-mc | 7 | 6 | 1 | 6 | 1 | 0 |
| emco-winnc-sinumerik840d-mc | 21 | 18 | 3 | 18 | 3 | 0 |
| emco-winnc-sinumerik840d-tc | 21 | 19 | 3 | 19 | 3 | 0 |
| emco-winnc-tnc426-mc | 26 | 22 | 4 | 22 | 4 | 0 |
| fanuc-0i-m | 1 | 0 | 1 | 0 | 1 | 0 |

Most flagged fields named an alarm or error number: the number was removed and the behaviour kept. The rest were address lists and sentences close to the manual; lists became a count with the first and last word.

Re-check of the 6901 new lines: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or other CAM post processors, no probing-macro code and no measuring-cycle sources. A probing or measuring cycle is dropped by subject. The controls' own probe and skip G-codes are control behaviour and stay.

No fact was dropped. The sources hold no measuring-cycle chapter. Kept as control behaviour: the measuring instructions of the Siemens NC language (MEAS, MEAW), the touch probe on/off codes M73 and M74 of the Doosan lathe, and manual tool setting with a dial comparator (EMCOTRONIC M1).

No new drop.

## c. Unverified

Every fact with `verified` other than `yes` was dropped, as in batches 1-15. This includes the value `fixed` (a fact that the checker corrected).

## d. Private data

All new text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, library names and ids, and long hashes. The Daewoo manual prints its author's name; the source title leaves it out.

Source ids are replaced by the public title and part number. Sources of the new lines:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| adtech-cnc4340 | `ADT-CNC4340-XT20060411` | Adtech ADT-CNC4340 milling control system user manual, XT20060411 | 16.0, 2008-11-26 | Chinese-language manual, title translated |
| daewoo-fanuc-mc | `Daewoo-MC-Programming-Manual` | Programming Manual For all Daewoo Machining Centers Using Fanuc Controls | 2006 | no part number printed |
| denford-lathe | `Denford-Mirac-PC` | Denford Mirac PC CNC Lathe User's Manual | 1.11.02 |  |
| doosan-ezguide-i-mc | `eZGuide-i-Mill-MCTOPEEZG41` | Doosan Infracore EZ Guide-i Machining Center Operation Manual, MCTOPEEZG41 |  |  |
| doosan-fanuc-30-lathe | `Doosan-NC-Turning-FANUC-30-Series` | Doosan Infracore NC-Programming Manual for Turning Centers with Fanuc 30 Series Controls |  | no part number printed |
| emag-fanuc-lathe | `EMAG-Turning-DIN-ISO-Training` | EMAG Academy CNC - Programming T DIN / ISO, training manual |  | no part number printed |
| emco-emcotronic-m1 | `EMCO-M1-Progr-FR-DC1.11` | EMCO EMCOTRONIC M1 Programming Instruction, Ref.No. FR4243 |  | French-language manual |
| emco-winnc-sinumerik810-mc | `EMCO-WinNC-Sinumerik-810-820-M-13.70` | EMCO WinNC SINUMERIK 810/820 M Software Description, Ref.No. EN 1803 | J 2003-10 |  |
| emco-winnc-sinumerik840d-mc | `EMCO-EN1814-G-840D-Mill` | EMCO WinNC SINUMERIK 810D/840D Milling Software Description, Ref.No. EN 1814 | G 2007-06 |  |
| emco-winnc-sinumerik840d-tc | `EMCO-WinNC-840D-Turn` | EMCO WinNC SINUMERIK 810D/840D Turning Software Description, Ref.No. EN 1815 | G 2007-06 |  |
| emco-winnc-tnc426-mc | `EMCO-EN1816-E-TNC426` | EMCO WinNC Heidenhain TNC 426 Conversational Software Description, Ref.No. EN 1816 | E 2013-12 |  |
| fanuc-0i-m | `Dugard-FANUC-0iM-training` | Dugard FANUC 0i-M Training Manual |  | no part number printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Alarm and message lists go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot). For the others they are held and listed by key and page for the owner to decide.

## f. Sources with no public title

None.

## g. Cited pages with no text

None.

## Reproduce

The export scripts read the private knowledge graph and the user's own document library, so they are not in this repository. `cargo test -p ncfacts` checks the committed data (schema, key rules, sort order, duplicates, pinned counts, and the guards of `crates/ncfacts/tests/data_batch_16.rs`).
