# kg-facts pilot export: audit

Audit of the first kg-facts export (CamCraftLabs#2) for six controls: `fanuc-0if-mc`, `grbl`, `haas-ngc-mill`, `linuxcnc`, `sinumerik-840d`, `tormach-pathpilot`. Every fact exported from the knowledge graph for these controls went through the checks below. The page texts were read locally for the audit only; no page text, PDF or kb file is in this repository.

## Summary

| control | in kg | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|
| fanuc-0if-mc | 1642 | 572 | 468 | 3 | 1 | 0 | 1070 | 0 | 104 | 0 |
| grbl | 250 | 235 | 235 | 2 | 0 | 0 | 15 | 0 | 0 | 0 |
| haas-ngc-mill | 2700 | 2652 | 2601 | 63 | 11 | 0 | 48 | 9 | 42 | 0 |
| linuxcnc | 1430 | 1326 | 1326 | 13 | 6 | 0 | 104 | 0 | 0 | 0 |
| sinumerik-840d | 11490 | 11033 | 9341 | 111 | 36 | 0 | 457 | 1522 | 170 | 0 |
| tormach-pathpilot | 1413 | 1231 | 1170 | 28 | 9 | 0 | 182 | 61 | 0 | 0 |
| **total** | **18925** | **17049** | **15141** | **220** | **63** | **0** | **1876** | **1592** | **316** | **0** |

*in kg*: all facts of the control in the knowledge graph. *exported*: lines in `data/kg-facts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (section e). *dropped: duplicate*: two kg facts that became the same claim (same key, object, source and page) after the source ids were mapped to public titles; one line is kept.

## a. Wording (no copied text)

Method: `note` and `object` of every verified fact were lower-cased, punctuation removed, and split into words. Any run of **8 or more consecutive words** that also occurs in the cited page (PDF sources: the cited page and its two neighbours; web sources without pages: the whole document) flagged the field. Flagged notes and objects were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. After rewriting, the whole export was checked again with the same rule.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| fanuc-0if-mc | 4 | 3 | 1 | 3 | 1 | 0 |
| grbl | 2 | 2 | 0 | 2 | 0 | 0 |
| haas-ngc-mill | 63 | 57 | 10 | 63 | 11 | 0 |
| linuxcnc | 19 | 13 | 6 | 13 | 6 | 0 |
| sinumerik-840d | 147 | 111 | 36 | 111 | 36 | 0 |
| tormach-pathpilot | 37 | 28 | 9 | 28 | 9 | 0 |

Most flagged fields were not prose but long ordered lists: cycle call signatures (Sinumerik CYCLExx parameter lists), address-letter lists of canned cycles, and axis-letter lists. The rewrite keeps the meaning but is lossy for those: unordered letter lists were re-ordered, and full ordered parameter lists were replaced by a count and the first/last names (for example "17 positional parameters, _TEXT to _CODEP"). A later export can carry exact signatures as structured data (one fact per parameter position) instead of a copied list.

Flagged counts are for facts that stayed in the export after sections b, c and e. Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): no probing-macro code and nothing about CAM post processors of other vendors. Plain G/M-code facts are kept only when they clearly describe control behaviour.

Whole sources dropped:

- `sinumerik-840d` / SINUMERIK 840D sl/840D/840Di sl Measuring Cycles Programming Manual 6FC5398-4BP20-1BA0: **1516** facts. Siemens measuring cycles manual (probing cycle programs).
- `tormach-pathpilot` / Tormach Knowledge Base: CAM Driven Probing: **54** facts. Probing-subroutine interface (probing macro code).

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `#10121` | is_a | MRZP calibration probing (probing macro routine) |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `#10122` | is_a | MRZP calibration probing (probing macro routine) |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `#10123` | is_a | MRZP calibration probing (probing macro routine) |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `#10550-#10599` | is_a | probe-calibration variables of the probing macro package |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `#10550-#10699` | is_a | probe-calibration variables of the probing macro package |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `#550-#699` | is_a | probe-calibration variables of the probing macro package |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `M109` | conflicts_with | Renishaw WIPS macro package: reserved macro variables |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `MRZP` | alarm_if | MRZP calibration probing (probing macro routine) |
| haas-ngc-mill | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | `probe` | note | Renishaw probing macros called via G65 (9xxxx programs) |
| sinumerik-840d | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | `$TC_CARR35..$TC_CARR40` | is_a | toolholder data for measuring cycles |
| sinumerik-840d | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | `calibrate probe (shopmill)` | is_a | ShopMill probe calibration cycle |
| sinumerik-840d | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | `measure tool (shopmill)` | is_a | ShopMill measuring cycle |
| sinumerik-840d | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | `measuring cycle support` | note | ShopMill measuring-cycle support |
| sinumerik-840d | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | `workpiece zero measurement (shopmill)` | is_a | ShopMill measuring cycle |
| sinumerik-840d | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | `workpiece zero measurement (shopmill)` | word_meaning | ShopMill measuring cycle |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `G30` | note | post-processor writing advice, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `G64` | note | remark on the document's own table, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `M6` | same_block | post-processor writing advice, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `PathPilot` | note | post-processor writing advice, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `PathPilot` | note | general compatibility claim, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `program syntax` | note | post-processor output advice, not clearly control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `program syntax` | note | post-processor output advice, not clearly control behaviour |

Kept on purpose: `tormach-pathpilot` *PathPilot Post Processor Guidelines* is Tormach's own description of what PathPilot accepts (supported G/M-code tables, Fanuc deviations, lathe tool calls); it is not about Autodesk/Fusion posts. Its control-behaviour facts are kept; the post-writing advice is dropped (above). Built-in probe G-codes of the controls (Haas G31/G35/G36/G37/G136/M75, probe-select M59/M69, Settings 59-63; FANUC G31 skip; G38.x in LinuxCNC, Grbl and PathPilot; Sinumerik ISO-dialect G31) are control behaviour and are kept. Six kept Haas facts (G31, G136, Settings 59-62) named the Renishaw/WIPS probe package in passing; their notes were reworded to drop the vendor reference (counted as reworded in a). No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS.

## c. Unverified

Every fact with `verified` other than `yes` was dropped; in the kg these are the values `fixed` and `no`. This also covers the instruction for `fanuc-0if-mc` (verified facts only).

| control | dropped |
|---|---|
| fanuc-0if-mc | 1070 |
| grbl | 15 |
| haas-ngc-mill | 48 |
| linuxcnc | 104 |
| sinumerik-840d | 457 |
| tormach-pathpilot | 182 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses and personal names. One hit, kept: a `tormach-pathpilot` note names `~/images`, which is the image folder on the PathPilot controller itself (control behaviour, not a local path of ours).

Source ids: the kg's internal document ids are replaced by the public title and part number. Mapping:

| kg doc id | `source` in data | `edition` | note |
|---|---|---|---|
| `6FC5398-3BP20-1BA0-01-2008` | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 01/2008 |  |
| `6FC5398-4AP10-2BA0-01-2008` | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | 01/2008 |  |
| `6FC5398-4BP20-1BA0-01-2008` | SINUMERIK 840D sl/840D/840Di sl Measuring Cycles Programming Manual 6FC5398-4BP20-1BA0 | 01/2008 |  |
| `6FC5398-5AP10-2BA0-01-2008` | SINUMERIK 840D sl ShopTurn Operation/Programming 6FC5398-5AP10-2BA0 | 01/2008 |  |
| `6FC5398-7BP40-3BA2-07-2021` | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 07/2021 |  |
| `96-8210-RevV-2025-12` | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | Rev V, 2025-12 |  |
| `A5E40869423B-AB-12-2018` | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 12/2018 |  |
| `A5E40869460B-AB-12-2018` | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 12/2018 |  |
| `B-64697EN/01` | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 01 (2021) |  |
| `D74F-0210-PB11-02.1-2018` | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 2018 |  |
| `DMG-Trainings-Akademie-840D-Tabellen-NHX5000` | DMG-Trainings-Akademie-840D-Tabellen-NHX5000 |  | no clear public title or part number; kept the kg id (not personal) |
| `Grbl-v1.1-wiki` | Grbl v1.1 wiki (github.com/gnea/grbl) | v1.1 | web wiki; pdf_page is the index of the wiki page read |
| `KB-1100MX-Programming` | Tormach Knowledge Base: Programming - 1100MX |  |  |
| `KB-15L-Programming` | Tormach Knowledge Base: Programming - 15L |  |  |
| `KB-CAM-Driven-Probing` | Tormach Knowledge Base: CAM Driven Probing |  |  |
| `KB-G64-M59-Guide` | Tormach Knowledge Base: G64/M59 Guide |  |  |
| `KB-Macro-Programming` | Tormach Knowledge Base: Macro Programming |  |  |
| `KB-Post-Processor-Guidelines` | Tormach Knowledge Base: PathPilot Post Processor Guidelines |  |  |
| `LinuxCNC-2.9.7-Docs-ch11` | LinuxCNC Documentation (PDF) | 2.9.7 |  |
| `LinuxCNC-2.9.7-Docs-ch9-remap` | LinuxCNC Documentation (PDF) | 2.9.7 |  |
| `Mill-ProgrammingWorkbook-2015` | Haas Mill Programming Workbook | 2015 |  |
| `TC-Conditional-Subroutines-Reference` | Tormach: Conditional Subroutines and Logic in CNC Programming |  |  |
| `TC-Functions-Reference` | Tormach: CNC Programming Functions Reference |  |  |
| `TC-Looping-Subroutines-Reference` | Tormach: G-Code Looping Subroutines Reference |  |  |
| `TC-M30-M99-Cycle-Count-Repeat-Return` | Tormach: M30 and M99 G-Code Commands |  |  |
| `TC-Named-Parameters-Reference` | Tormach: CNC Named Parameters Reference |  |  |
| `TC-Numbered-Parameter-Reference` | Tormach: G-Code Numbered Parameters Reference |  |  |
| `TC-Repeating-Subroutines-Reference` | Tormach: Repeat and Endrepeat Subroutines Reference |  |  |
| `TC-Subroutines-Reference` | Tormach: CNC Programming Subroutines Reference |  |  |
| `TC-Supported-G-Codes-Reference` | Tormach: Supported CNC G-Codes Reference for PathPilot |  |  |
| `TC-Supported-M-Codes-Reference` | Tormach: Supported CNC M-Codes Reference for PathPilot |  |  |
| `UM10586-1100MX-Programming` | Tormach UM10586 1100MX Operator's Manual | 0626A |  |
| `UM10751-Lathe-Programming` | Tormach UM10751 PathPilot User Guide for Lathes | 1223A |  |

`extractor` is the model name (`gemini`); `extracted_at` is the date of the checked extraction file. No personal name is in the data.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. A complete list of a manual's alarms or messages may carry database-right risk even when each line is in our own words. Pilot decision: include them only for the open/public docs (`grbl`, `linuxcnc`, `tormach-pathpilot`); hold them out of `data/` for the others.

| control | bulk-list facts (after b, c) | in data/ | held out |
|---|---|---|---|
| fanuc-0if-mc | 104 | 0 | 104 |
| grbl | 51 | 51 | 0 |
| haas-ngc-mill | 42 | 0 | 42 |
| linuxcnc | 180 | 180 | 0 |
| sinumerik-840d | 170 | 0 | 170 |
| tormach-pathpilot | 100 | 100 | 0 |

Held-out facts, listed by key and citation only (the claim text stays in the knowledge graph until the owner decides):

<details><summary>fanuc-0if-mc: 104 facts</summary>

| subject | qualifier | predicate | source | page |
|---|---|---|---|---|
| `%` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 121 |
| `BG0140` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `G02` | FANUC America training-option | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 136 |
| `G22` | FANUC America training-option | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 151 |
| `G28` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 211 |
| `G28` | 0i-F Plus-M series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 296 |
| `G67` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 305 |
| `G91.1` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 175 |
| `PS0003` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0003` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0004` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0004` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0004` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0005` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0005` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0006` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0006` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0007` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0007` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0009` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0009` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0010` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0010` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 110 |
| `PS0011` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0015` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0020` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `PS0021` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0022` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0030` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0031` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0032` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0033` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0034` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0035` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0037` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 411 |
| `PS0041` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0042` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0044` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0045` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0046` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0047` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0048` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0049` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0050` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0051` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0054` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0056` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0057` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0058` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 412 |
| `PS0070` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 413 |
| `PS0072` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 413 |
| `PS0073` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0074` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0075` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0076` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0077` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0078` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0080` | 0i-F Plus-T series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0081` | 0i-F Plus-M series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0081` | 0i-F Plus-T series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 414 |
| `PS0082` | 0i-F Plus-M series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 415 |
| `PS0082` | 0i-F Plus-T series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 415 |
| `PS0083` | 0i-F Plus-M series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 415 |
| `PS0083` | 0i-F Plus-T series | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 415 |
| `PS0092` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 415 |
| `PS0111` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 416 |
| `PS0112` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 416 |
| `PS0114` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 416 |
| `PS0115` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 416 |
| `PS0116` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 416 |
| `PS0118` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0119` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0122` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0123` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0124` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0125` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0125` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 109 |
| `PS0126` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0127` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0128` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0129` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0136` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0137` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0142` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0143` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0144` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0145` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 417 |
| `PS0149` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 418 |
| `PS0150` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 418 |
| `PS0151` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 418 |
| `PS0153` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 418 |
| `PS0155` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 418 |
| `PS0156` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 418 |
| `PS0175` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 419 |
| `PS0176` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 419 |
| `PS0190` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 420 |
| `PS0197` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 420 |
| `PS0200` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 420 |
| `PS0201` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 420 |
| `PS0202` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 420 |
| `SR0001` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 410 |
| `SR5010` | FANUC America training | alarm_if | FANUC America Setup, Programming and Machining D74F-0210-PB11/02.1 | 111 |
| `block` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 257 |
| `circular-interpolation` | 0i-F Plus | alarm_if | FANUC Series 0i-MODEL F Plus Operation and Maintenance Handbook B-64697EN/01 | 256 |

</details>

<details><summary>haas-ngc-mill: 42 facts</summary>

| subject | qualifier | predicate | source | page |
|---|---|---|---|---|
| `G01` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 357 |
| `G150` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 433 |
| `G150` |  | alarm_if | Haas Mill Programming Workbook | 120 |
| `G156` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 445 |
| `G167` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 446 |
| `G20` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 371 |
| `G234` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 448 |
| `G268` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 458 |
| `G31` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 372 |
| `G36` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 376 |
| `G43` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 243 |
| `G65` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 345 |
| `G65` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 345 |
| `G65` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 393 |
| `G65` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 394 |
| `G66` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 347 |
| `G66` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 395 |
| `M48` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 478 |
| `M71` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 481 |
| `M71 Q` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 555 |
| `M78` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 482 |
| `M79` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 482 |
| `M90` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 484 |
| `M95` |  | alarm_if | Haas Mill Programming Workbook | 130 |
| `M98` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 262 |
| `M98` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 487 |
| `Setting 15` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 509 |
| `Setting 15` |  | alarm_if | Haas Mill Programming Workbook | 18 |
| `Setting 266` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 538 |
| `Setting 276` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 541 |
| `Setting 32` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 511 |
| `Setting 36` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 512 |
| `Settings 188-190` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 528 |
| `WHILE` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 342 |
| `cutter-comp` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 252 |
| `cutter-comp` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 252 |
| `cutter-comp` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 253 |
| `cutter-comp` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 256 |
| `macro-address-substitution` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 330 |
| `macro-aliasing` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 349 |
| `macro-expression` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 344 |
| `subprogram` |  | alarm_if | Haas Mill Operator's Manual, Next Generation Control, 96-8210 | 246 |

</details>

<details><summary>sinumerik-840d: 170 facts</summary>

| subject | qualifier | predicate | source | page |
|---|---|---|---|---|
| `$P_BFRAME` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 309 |
| `$P_TOOLENV` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 472 |
| `$P_UBFR` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 308 |
| `$TC_CARR23` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 445 |
| `$TC_CARR47..$TC_CARR54` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 443 |
| `$TC_CARR61..$TC_CARR63` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 443 |
| `A4, B4, C4` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 334 |
| `ASPLINE` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 253 |
| `AXNAME` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 86 |
| `BSPLINE` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 253 |
| `CALLPATH` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 200 |
| `CHANDATA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 223 |
| `CHF` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 259 |
| `CORROF` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 361 |
| `CSPLINE` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 253 |
| `CT` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 212 |
| `CUT3DFD` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 425 |
| `CYCLE60` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 290 |
| `CYCLE60` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 294 |
| `CYCLE60` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 296 |
| `CYCLE71` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 158 |
| `CYCLE71` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 162 |
| `CYCLE72` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 163 |
| `CYCLE72` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 170 |
| `CYCLE72` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 172 |
| `CYCLE73` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 207 |
| `CYCLE76` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 175 |
| `CYCLE77` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 181 |
| `CYCLE800` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 221 |
| `CYCLE81` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 46 |
| `CYCLE81` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 46 |
| `CYCLE83` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 55 |
| `CYCLE83` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 55 |
| `CYCLE84` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 62 |
| `CYCLE840` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 69 |
| `CYCLE86` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 77 |
| `CYCLE86` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 78 |
| `CYCLE87` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 81 |
| `CYCLE88` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 84 |
| `CYCLE90` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 110 |
| `CYCLE90` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 110 |
| `CYCLE93` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 323 |
| `CYCLE93` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 326 |
| `CYCLE93` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 326 |
| `CYCLE93` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 327 |
| `CYCLE94` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 330 |
| `CYCLE94` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 330 |
| `CYCLE94` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 331 |
| `CYCLE94` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 332 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 343 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 344 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 345 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 345 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 345 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 346 |
| `CYCLE95` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 346 |
| `CYCLE96` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 349 |
| `CYCLE96` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 349 |
| `CYCLE96` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 350 |
| `CYCLE96` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 350 |
| `CYCLE97` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 354 |
| `CYCLE97` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 357 |
| `CYCLE98` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 365 |
| `DISRP` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 292 |
| `DITS` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 241 |
| `ESR` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 663 |
| `EXTCALL` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 202 |
| `F` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 29 |
| `FD` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 136 |
| `FRCM` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 259 |
| `G-code macro call` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 148 |
| `G-code macro call` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 148 |
| `G01` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 35 |
| `G02 / G03` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 37 |
| `G02.2 / G03.2` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 43 |
| `G10.6` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 134 |
| `G17` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 58 |
| `G27` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 48 |
| `G31` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 135 |
| `G331` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 254 |
| `G331` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 255 |
| `G40` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 74 |
| `G41` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 309 |
| `G41` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 73 |
| `G461` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 299 |
| `G462` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 299 |
| `G65` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 129 |
| `G66` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 129 |
| `G68` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 60 |
| `G74` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 119 |
| `G74` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 119 |
| `G74` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 119 |
| `G84` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 116 |
| `G84` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 117 |
| `G84` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 117 |
| `GOTO` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 102 |
| `INIT` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 121 |
| `INVCCW` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 219 |
| `INVCCW` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 219 |
| `INVCW` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 219 |
| `INVCW` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 219 |
| `LIFTFAST` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 130 |
| `LONGHOLE` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 111 |
| `LONGHOLE` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 111 |
| `LONGHOLE` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 115 |
| `M macro call` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 82 |
| `M96` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 130 |
| `M96` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 139 |
| `M97` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 139 |
| `M98` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 128 |
| `M98` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 128 |
| `M99` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 128 |
| `MEASA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `MEASA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `MEASA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `MEASA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `MEAWA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `MEAWA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `MEAWA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 277 |
| `NCU global frames` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 307 |
| `NCU global frames` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 307 |
| `NUMBER` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 86 |
| `OMA1 ... OMA5` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 278 |
| `ORIROTC` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 352 |
| `ORISOLH` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 454 |
| `PHU` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 44 |
| `POCKET1` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 136 |
| `POCKET1` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 137 |
| `POCKET2` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 140 |
| `POCKET2` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 141 |
| `POCKET3` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 145 |
| `POCKET3` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 148 |
| `POCKET3` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 149 |
| `POCKET4` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 153 |
| `POCKET4` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 154 |
| `POCKET4` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 155 |
| `POLFA` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 661 |
| `PO[]` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 263 |
| `REAL` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 58 |
| `REDEF` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 42 |
| `REDEF` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 46 |
| `RND` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 259 |
| `RP` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 187 |
| `SCC` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 105 |
| `SET` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 56 |
| `SETDNO` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 439 |
| `SLOT1` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 117 |
| `SLOT1` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 117 |
| `SLOT1` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 122 |
| `SLOT1` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 124 |
| `SLOT2` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 128 |
| `SLOT2` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 130 |
| `SLOT2` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 130 |
| `SPRINT` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 97 |
| `T` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 66 |
| `TCOFR` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 448 |
| `TRACON` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 366 |
| `contour definition (shopmill)` | shopmill | alarm_if | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | 203 |
| `contour definition (shopturn)` | shopturn | alarm_if | SINUMERIK 840D sl ShopTurn Operation/Programming 6FC5398-5AP10-2BA0 | 283 |
| `contour pocket roughing (shopmill)` | shopmill | alarm_if | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | 213 |
| `drilling pattern cycles` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 91 |
| `drilling pattern cycles` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 91 |
| `lead link axes` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 404 |
| `positioning axes` |  | alarm_if | SINUMERIK 840D sl Fundamentals Programming Manual A5E40869423B AB | 400 |
| `skip block (/)` | iso-dialect | alarm_if | SINUMERIK ONE / 840D sl / 828D ISO Milling Programming Manual 6FC5398-7BP40-3BA2 | 26 |
| `standard cycle` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 16 |
| `standard cycle` |  | alarm_if | SINUMERIK 840D sl/840D/840Di sl Cycles Programming Manual 6FC5398-3BP20-1BA0 | 18 |
| `swiveling (shopmill)` | shopmill | alarm_if | SINUMERIK 840D sl ShopMill Operation/Programming 6FC5398-4AP10-2BA0 | 317 |
| `transformation` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 379 |
| `type conversion` |  | alarm_if | SINUMERIK 840D sl Job Planning Programming Manual A5E40869460B AB | 83 |

</details>

## Reproduce

The export and audit scripts read the private knowledge graph and kb, so they are not in this repository. The committed data is checked by `cargo test -p kg-facts` (schema, key rules, sort order, duplicates).
