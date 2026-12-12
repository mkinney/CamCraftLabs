# ncfacts full export, batch 11/11: audit

Audit of batch 11 of the full ncfacts export (CamCraftLabs#435: the kg controls that batches 1-7 of CamCraftLabs#2 did not have): 13 controls, `num-1060t`, `num-760t`, `okuma-osp-u100m`, `okuma-osp5020l`, `osai-10`, `romi-fanuc-0itd-lathe`, `sinumerik-801`, `sinumerik-802d-mill`, `sinumerik-802d-turn`, `syntec-lathe`, `syntec-mill`, `traub-tx8f`, `yasnac-lx3`. The rules are the ones of batches 1-7, with the batch 6 alarm-number rule applied to every control (section e). The base rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-11-held.md`](batch-11-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| num-1060t | 678 | 542 | 355 | 0 | 0 | 0 | 136 | 0 | 187 | 0 | 0 | 0 |
| num-760t | 184 | 140 | 0 | 0 | 0 | 0 | 44 | 140 | 0 | 0 | 0 | 0 |
| okuma-osp-u100m | 2334 | 2277 | 2189 | 10 | 16 | 0 | 57 | 24 | 64 | 0 | 0 | 0 |
| okuma-osp5020l | 945 | 651 | 270 | 29 | 2 | 0 | 294 | 41 | 339 | 0 | 0 | 1 |
| osai-10 | 1345 | 1207 | 969 | 9 | 4 | 0 | 138 | 5 | 233 | 0 | 0 | 0 |
| romi-fanuc-0itd-lathe | 629 | 496 | 494 | 1 | 2 | 0 | 133 | 0 | 0 | 0 | 0 | 2 |
| sinumerik-801 | 322 | 270 | 33 | 0 | 0 | 0 | 52 | 0 | 237 | 0 | 0 | 0 |
| sinumerik-802d-mill | 2187 | 2170 | 2068 | 13 | 3 | 0 | 17 | 0 | 102 | 0 | 0 | 0 |
| sinumerik-802d-turn | 983 | 776 | 754 | 1 | 1 | 0 | 207 | 0 | 22 | 0 | 0 | 0 |
| syntec-lathe | 1212 | 965 | 915 | 9 | 0 | 0 | 247 | 0 | 48 | 0 | 0 | 2 |
| syntec-mill | 1802 | 1456 | 1413 | 66 | 26 | 0 | 346 | 0 | 43 | 0 | 0 | 0 |
| traub-tx8f | 419 | 346 | 346 | 2 | 4 | 0 | 73 | 0 | 0 | 0 | 0 | 0 |
| yasnac-lx3 | 2169 | 1500 | 1350 | 23 | 11 | 0 | 669 | 0 | 150 | 0 | 0 | 0 |
| **total** | **15209** | **12796** | **11156** | **163** | **69** | **0** | **2413** | **210** | **1425** | **0** | **0** | **5** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| num-1060t | 0 | 0 | 0 | 0 | 0 | 0 |
| num-760t | 0 | 0 | 0 | 0 | 0 | 0 |
| okuma-osp-u100m | 21 | 10 | 12 | 10 | 16 | 0 |
| okuma-osp5020l | 31 | 29 | 2 | 29 | 2 | 0 |
| osai-10 | 12 | 8 | 4 | 9 | 4 | 0 |
| romi-fanuc-0itd-lathe | 3 | 1 | 2 | 1 | 2 | 0 |
| sinumerik-801 | 0 | 0 | 0 | 0 | 0 | 0 |
| sinumerik-802d-mill | 16 | 13 | 3 | 13 | 3 | 0 |
| sinumerik-802d-turn | 1 | 1 | 1 | 1 | 1 | 0 |
| syntec-lathe | 7 | 7 | 0 | 9 | 0 | 0 |
| syntec-mill | 60 | 35 | 25 | 66 | 26 | 0 |
| traub-tx8f | 6 | 2 | 4 | 2 | 4 | 0 |
| yasnac-lx3 | 33 | 23 | 11 | 23 | 11 | 0 |

Most flagged fields were address and parameter lists, code-to-meaning tables, software version lists and stock phrases (dwell at hole bottom, plane selection, parameter ranges). Address lists were sorted alphabetically or written as a count with an unordered set (Traub G0/G1 words, SINUMERIK SLOT2/POCKET4 parameters, YASNAC macro argument letters), code tables were written value-first or regrouped, long version lists were shortened to the first release. The batch 6 rule removed the alarm number from Okuma, YASNAC and the other notes ('raises an alarm'); overrides also removed the alarm numbers that the filter does not catch ('Alarm No. nnnn' and the prefixed Syntec and OSAI codes). SINUMERIK five-digit alarm numbers stay, as in batch 7. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped:

- `num-760t` / NUM 720T/750T/760T-TX Cycles de palpage tour, fr-938864/1: **140** facts. NUM lathe probing-cycle manual (Cycles de palpage tour): measuring-cycle source, dropped whole

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| okuma-osp-u100m | Okuma CNC Systems OSP-U100M/OSP-U10M Programming Manual, Pub. No. 4186-E-R1 (ME33-012-R2) | `VFST` | 6 | is_a, limit, note | mode flag read by the automatic tool length measurement / breakage detection maker subprogram (value a measuring function reads, batch 4/6 rule) |
| okuma-osp-u100m | Okuma CNC Systems OSP-U100M/OSP-U10M Programming Manual, Pub. No. 4186-E-R1 (ME33-012-R2) | `VNUM` | 2 | limit, note | in-process/post-process gauging data or judgement variable (measured results, gauging point numbers), dropped as a whole subject (batch 6 Okuma rule) |
| okuma-osp-u100m | Okuma CNC Systems OSP-U100M/OSP-U10M Programming Manual, Pub. No. 4186-E-R1 (ME33-012-R2) | `VOK1` | 3 | limit, note | in-process/post-process gauging data or judgement variable (measured results, gauging point numbers), dropped as a whole subject (batch 6 Okuma rule) |
| okuma-osp-u100m | Okuma CNC Systems OSP-U100M/OSP-U10M Programming Manual, Pub. No. 4186-E-R1 (ME33-012-R2) | `VOK2` | 3 | alarm_if, limit, note | in-process/post-process gauging data or judgement variable (measured results, gauging point numbers), dropped as a whole subject (batch 6 Okuma rule) |
| okuma-osp-u100m | Okuma CNC Systems OSP-U100M/OSP-U10M Programming Manual, Pub. No. 4186-E-R1 (ME33-012-R2) | `VSPSB` | 10 | is_a, note | spec code that reports the installed OEM measuring maker-subprogram packages (batch 6 Okuma rule) |
| osai-10 | OSAI 10 Series CNC Programming Manual, Code 45004457K | `G73` | 2 | in_modal_group, power_on_default | hole probing cycle (multi-touch centre finding), dropped as a measuring cycle like MASSO G38.7 (batch 5) and the Sodick pickup programs (batch 7) |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `DNG` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `DOK` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF` | alarm_if | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF NC program` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF NG LIMIT` | alarm_if | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF NG LIMIT` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF OK LIMIT` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF OK LIMIT` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF RF POINT` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | takes_word | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | takes_word | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | takes_word | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | takes_word | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | takes_word | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | takes_word | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauge process` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauging cycle start point` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauging start point` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauging start point` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF gauging start point` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF test mode` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `IGF test mode` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `OCNCK` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `OMSSF` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `dimension-parameter-48` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `dimension-parameter-49` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `dimension-parameter-50` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `dimension-parameter-51` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `dimension-parameter-52` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| okuma-osp5020l | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | `gauging-cycle` | note | One-Touch IGF in-process gauging cycle section (gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms), dropped by page range |
| osai-10 | OSAI 10 Series CNC Programming Manual, Code 45004457K | `G41` | conflicts_with | names the G73 hole probing cycle (single fact that names a probe cycle, as in batch 4) |
| osai-10 | OSAI 10 Series CNC Programming Manual, Code 45004457K | `G42` | conflicts_with | names the G73 hole probing cycle (single fact that names a probe cycle, as in batch 4) |
| osai-10 | OSAI 10 Series CNC Programming Manual, Code 45004457K | `G70` | note | names the G73 hole probing cycle (single fact that names a probe cycle, as in batch 4) |

Dropped as a whole source: the NUM 720T/750T/760T-TX lathe probing-cycle manual (Cycles de palpage tour, the only source of num-760t, 140 verified facts). Dropped by subject: the OSP-U100M gauging judgement and number variables VOK1, VOK2 and VNUM, the measuring maker-subprogram spec code VSPSB (batch 6 Okuma rule), and VFST, the mode flag that the automatic tool length measurement and breakage detection maker subprogram reads; the OSAI 10 G73 hole probing cycle. Dropped by page range: the One-Touch IGF in-process gauging section of the OSP5020L manual (pages 377-388: gauge process, NG/OK limits, gauging dimension parameters 48-52, gauge-cycle subprograms). Dropped as single facts: three OSAI facts that name G73. Kept on purpose as control behaviour: Okuma G31 and the G30 gauging-cycle L limit, the touch-sensor and sensor air-blow M-codes M144/M145/M154/M155 and VSAP*; OSAI G72 single-point probing and G74 deviation measurement; SINUMERIK MEAS/MEAW with $AA_MM/$AA_MW/$AC_MEA; Syntec G31 and the G37/G37.1 automatic tool length measurement G-codes with Pr4055-Pr4059; ROMI G37 automatic tool wear offset and G63 tool-eye zeroing; YASNAC G31, #5061/#5062, the tool-setter and high-frequency skip settings. The NUM 1020-1060 axis 'measurement' variables and M66-M69 are encoder (measuring system) functions, not probing, and stay. No exported fact names a probe vendor.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_11.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| num-1060t | 136 |
| num-760t | 44 |
| okuma-osp-u100m | 57 |
| okuma-osp5020l | 294 |
| osai-10 | 138 |
| romi-fanuc-0itd-lathe | 133 |
| sinumerik-801 | 52 |
| sinumerik-802d-mill | 17 |
| sinumerik-802d-turn | 207 |
| syntec-lathe | 247 |
| syntec-mill | 346 |
| traub-tx8f | 73 |
| yasnac-lx3 | 669 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan of every exported subject, qualifier, object and note found no local paths, hosts, e-mail addresses, personal names, library terms or URLs, so no exception or extra reword was needed.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| num-1060t | `fr-938822/2` | NUM 1020/1040/1050/1060 T et G Manuel opérateur, 0100938822/2 (fr-938822/2) | 11-97 | French-language manual |
| num-760t | `fr-938864/1` | NUM 720T/750T/760T-TX Cycles de palpage tour, fr-938864/1 | Ed. 10-92 | measuring-cycle (probing cycle) manual; dropped whole (clean room) |
| okuma-osp-u100m | `ME33-012-R2` | Okuma CNC Systems OSP-U100M/OSP-U10M Programming Manual, Pub. No. 4186-E-R1 (ME33-012-R2) | 2nd Edition, Jan. 2001 | scanned copy; title from the cover |
| okuma-osp5020l | `3441-E` | Okuma OSP5020L CNC System, Interactive Manual Data Input Function One-Touch IGF, Operation Manual -Application-, Publication No. 3441-E-R2 (Part No. KPC-0089-00) | 3rd Edition, August 1996 | scanned copy; title from the cover |
| osai-10 | `45004457K-Rev09` | OSAI 10 Series CNC Programming Manual, Code 45004457K | Rev. 09, September 2000 |  |
| romi-fanuc-0itd-lathe | `T51169B` | ROMI Programming and Operation Manual, ROMI G / GL / GLM, CNC FANUC 0i-TD, T51169B |  | machine builder's manual; no edition printed |
| sinumerik-801 | `6FC5598-1CC20-0RP0` | SINUMERIK 801 Diagnostics Manual 6FC5598-1CC20-0RP0 | 11/2005 | Chinese-language alarm manual; title translated from the title page |
| sinumerik-802d-mill | `6FC5398-0CP10-6BA0-03-2011` | SINUMERIK 802D sl Milling Programming and Operating Manual 6FC5398-0CP10-6BA0 | 03/2011 | software version 1.4 SP7 |
| sinumerik-802d-turn | `6FC5698-2AA00-0RP3` | SINUMERIK 802D / 802D base line Operation and Programming, Turning 6FC5698-2AA00-0RP3 | 11/2003 | Chinese-language manual; title translated from the title page |
| syntec-lathe | `Syntec-CNC-Parameters-2019-05` | SYNTEC Machine Tool Products - SYNTEC CNC Parameters | modified 2019-05-30 | export of the maker's online documentation; no part number printed |
| syntec-lathe | `Syntec-Lathe-Program-Manual-V7.13` | SYNTEC Instruction Guide of Lathe Programming | Version 7.13, 2015/11/13 | no part number printed |
| syntec-mill | `Syntec-5-Axis-Function-Application-2020-09` | SYNTEC Machine Tool Products - 5-Axis Function Application Manual | modified 2020-09-25 | export of the maker's online documentation; no part number printed |
| syntec-mill | `Syntec-CNC-Parameters-2019-05` | SYNTEC Machine Tool Products - SYNTEC CNC Parameters | modified 2019-05-30 | export of the maker's online documentation; no part number printed |
| syntec-mill | `Syntec-Macro-Variable-2021-08` | SYNTEC Machine Tool Products - Macro Variable | modified 2021-05-31 | export of the maker's online documentation; no part number printed |
| syntec-mill | `Syntec-Mill-Program-Manual-V8.20` | SYNTEC Mill Machine Program Manual | Version 8.20, 2015/11/13 | no part number printed |
| traub-tx8f | `Traub-TX8F-PRT-06.60` | PRT 06.60 Computer Numerical Control Technology: CNC Turning & Programming II (ISO), course notes for the Traub TX 8F controller |  | training course notes; course code only, no publisher or edition printed |
| yasnac-lx3 | `TOE-C843-9.20D` | YASKAWA YASNAC LX3 CNC System for Turning Applications Instruction Manual, TOE-C843-9.20D | January 1993 | scanned copy; title from the cover, manual number and print date from the back cover |
| yasnac-lx3 | `TOE-C843-9.23D` | YASKAWA YASNAC LX3 CNC System for Turning Applications, Upgrading Function Instructions, TOE-C843-9.23D |  | scanned copy; title from the cover, manual number from the back cover; print year not legible |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide. Batch 6 rule, for every control here: a subject that starts with a 3 or 4 digit alarm number, or is a bare 3-6 digit number or a coded error number (`NCnnn`, `COR-nnn`, `OP-nn`, `MOT-nn`, `MAR-nnn`, and Mitsubishi program errors `Pnn`/`Pnnn`), or names an alarm number (`P/S alarm 074`), is held as a bulk-list fact, and a note or object that names an alarm number was reworded to keep the behaviour without the number (counted in a).

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| num-1060t | 187 | 0 | 187 |
| num-760t | 0 | 0 | 0 |
| okuma-osp-u100m | 64 | 0 | 64 |
| okuma-osp5020l | 339 | 0 | 339 |
| osai-10 | 233 | 0 | 233 |
| romi-fanuc-0itd-lathe | 0 | 0 | 0 |
| sinumerik-801 | 237 | 0 | 237 |
| sinumerik-802d-mill | 102 | 0 | 102 |
| sinumerik-802d-turn | 22 | 0 | 22 |
| syntec-lathe | 48 | 0 | 48 |
| syntec-mill | 43 | 0 | 43 |
| traub-tx8f | 0 | 0 | 0 |
| yasnac-lx3 | 150 | 0 | 150 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_11.rs`).
