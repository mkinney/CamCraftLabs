# ncfacts full export, batch 6/7: audit

Audit of batch 6 of the full ncfacts export (CamCraftLabs#2): 13 controls, `okuma-osp-e100l`, `okuma-osp-e100m`, `okuma-osp-p200l`, `okuma-osp-p200m`, `okuma-osp-p300`, `okuma-osp-u100l`, `okuma-osp5000l-g`, `okuma-osp5020m`, `planetcnc`, `prototrak`, `renishaw-okuma`, `richauto`, `ruida-rdc6445g`. The rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-6-held.md`](batch-6-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| okuma-osp-e100l | 2754 | 2493 | 2296 | 7 | 11 | 0 | 261 | 88 | 109 | 0 | 0 | 0 |
| okuma-osp-e100m | 2992 | 2792 | 2689 | 2 | 4 | 0 | 200 | 15 | 88 | 0 | 0 | 0 |
| okuma-osp-p200l | 2306 | 2080 | 1926 | 1 | 1 | 0 | 226 | 59 | 95 | 0 | 0 | 0 |
| okuma-osp-p200m | 2774 | 2628 | 2538 | 9 | 6 | 0 | 146 | 12 | 78 | 0 | 0 | 0 |
| okuma-osp-p300 | 382 | 335 | 156 | 0 | 0 | 0 | 47 | 2 | 177 | 0 | 0 | 0 |
| okuma-osp-u100l | 1756 | 1451 | 1109 | 11 | 1 | 0 | 305 | 0 | 342 | 0 | 0 | 0 |
| okuma-osp5000l-g | 1520 | 1332 | 1279 | 4 | 12 | 0 | 188 | 2 | 51 | 0 | 0 | 0 |
| okuma-osp5020m | 2793 | 2522 | 2427 | 11 | 3 | 0 | 271 | 4 | 91 | 0 | 0 | 0 |
| planetcnc | 263 | 235 | 235 | 6 | 0 | 0 | 28 | 0 | 0 | 0 | 0 | 0 |
| prototrak | 430 | 381 | 378 | 2 | 0 | 0 | 49 | 0 | 3 | 0 | 0 | 0 |
| renishaw-okuma | 116 | 106 | 0 | 0 | 0 | 0 | 10 | 106 | 0 | 0 | 0 | 0 |
| richauto | 175 | 161 | 161 | 2 | 0 | 0 | 14 | 0 | 0 | 0 | 0 | 0 |
| ruida-rdc6445g | 139 | 127 | 120 | 0 | 0 | 0 | 12 | 0 | 7 | 0 | 0 | 0 |
| **total** | **18400** | **16643** | **15314** | **55** | **38** | **0** | **1757** | **288** | **1041** | **0** | **0** | **0** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| okuma-osp-e100l | 18 | 7 | 11 | 7 | 11 | 0 |
| okuma-osp-e100m | 6 | 2 | 4 | 2 | 4 | 0 |
| okuma-osp-p200l | 2 | 1 | 1 | 1 | 1 | 0 |
| okuma-osp-p200m | 15 | 9 | 6 | 9 | 6 | 0 |
| okuma-osp-p300 | 0 | 0 | 0 | 0 | 0 | 0 |
| okuma-osp-u100l | 12 | 11 | 1 | 11 | 1 | 0 |
| okuma-osp5000l-g | 16 | 4 | 12 | 4 | 12 | 0 |
| okuma-osp5020m | 14 | 11 | 3 | 11 | 3 | 0 |
| planetcnc | 6 | 6 | 0 | 6 | 0 | 0 |
| prototrak | 2 | 2 | 0 | 2 | 0 | 0 |
| renishaw-okuma | 0 | 0 | 0 | 0 | 0 | 0 |
| richauto | 2 | 2 | 0 | 2 | 0 | 0 |
| ruida-rdc6445g | 0 | 0 | 0 | 0 | 0 | 0 |

Most flagged fields were reserved two-letter address lists, alarm-code tables, two-unit numeric ranges and stock phrases (optional parameter names, G14 alarm notes). Address lists were regrouped (each letter with suffix A or B) or sorted alphabetically, two-unit ranges keep the metric value only, long ordered lists (PlanetCNC execution stages, slope-machining statements) became a count with an unordered set. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped:

- `renishaw-okuma` / Renishaw Programming manual H-2000-6549-0C: EasySet software for Okuma E100, U100, P100, P200 and P300 controllers: **106** facts. probe-vendor probing software manual (tool-setting probe macros for Okuma controls), probing-macro source

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `M17` | 1 | is_a | data-transfer M-code of an external gauging system (post-process gauging) |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `M18` | 1 | is_a | data-transfer M-code of an external gauging system (post-process gauging) |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VCEJM` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VCNGC` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXAX` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXDR` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXFB` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXGF` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXOG` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXOK` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXPO` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXTO` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VEXTR` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VIMDX` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VIMDZ` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VMCN` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VTLNG` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMAB` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMBD` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMCD` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMCO` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMDR` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMDS` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMMC` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMMD` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMMO` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMNC` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMOG` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMON` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMPO` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMTG` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100l | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | `VXMXZ` | 3 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-e100m | Okuma CNC System OSP-E100M/OSP-E10M Programming Manual, Pub. No. 4292-E-R3 (ME33-015-R5) | `VNUM` | 4 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| okuma-osp-e100m | Okuma CNC System OSP-E100M/OSP-E10M Programming Manual, Pub. No. 4292-E-R3 (ME33-015-R5) | `VOK1` | 4 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| okuma-osp-e100m | Okuma CNC System OSP-E100M/OSP-E10M Programming Manual, Pub. No. 4292-E-R3 (ME33-015-R5) | `VOK2` | 5 | alarm_if, is_a, limit | gauging judgement/number variable written for measured-result printout |
| okuma-osp-e100m | Okuma CNC System OSP-E100M/OSP-E10M Programming Manual, Pub. No. 4292-E-R3 (ME33-015-R5) | `VSPSB` | 2 | is_a | spec code of the OEM measuring/probing maker-subprogram packages |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `M17` | 1 | is_a | data-transfer M-code of an external gauging system (post-process gauging) |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VCEJM` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VCNGC` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXAX` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXDR` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXFB` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXGF` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXOG` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXOK` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXPO` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXTO` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VEXTR` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VIMDX` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VIMDZ` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VMCN` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VTLNG` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMAB` | 1 | limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMBD` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMCD` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMCO` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMDR` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMDS` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMMC` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMMD` | 1 | limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMMO` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMNC` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMOG` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMON` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMPO` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMTG` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200l | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | `VXMXZ` | 2 | is_a, limit | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp-p200m | Okuma CNC System OSP-P200M/P200MA/P20M, OSP-P200M-R/P200MA-R/P20M-R Programming Manual, Pub. No. 5228-E-R9 (ME33-018-R10) | `VNUM` | 3 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| okuma-osp-p200m | Okuma CNC System OSP-P200M/P200MA/P20M, OSP-P200M-R/P200MA-R/P20M-R Programming Manual, Pub. No. 5228-E-R9 (ME33-018-R10) | `VOK1` | 3 | is_a, limit | gauging judgement/number variable written for measured-result printout |
| okuma-osp-p200m | Okuma CNC System OSP-P200M/P200MA/P20M, OSP-P200M-R/P200MA-R/P20M-R Programming Manual, Pub. No. 5228-E-R9 (ME33-018-R10) | `VOK2` | 4 | alarm_if, is_a, limit | gauging judgement/number variable written for measured-result printout |
| okuma-osp-p200m | Okuma CNC System OSP-P200M/P200MA/P20M, OSP-P200M-R/P200MA-R/P20M-R Programming Manual, Pub. No. 5228-E-R9 (ME33-018-R10) | `VSPSB` | 2 | is_a | spec code of the OEM measuring/probing maker-subprogram packages |
| okuma-osp-p300 | Okuma CNC System OSP-P300S/P300L Alarm & Error List, Pub. No. 5921-E (LE37-006-R1) | `2334 In-process gauging no spec.` | 1 | alarm_if | alarm of the in-process/post-process gauging option |
| okuma-osp-p300 | Okuma CNC System OSP-P300S/P300L Alarm & Error List, Pub. No. 5921-E (LE37-006-R1) | `2335 Post-process gauging no spec.` | 1 | alarm_if | alarm of the in-process/post-process gauging option |
| okuma-osp5000l-g | Okuma CNC Systems OSP5000L-G/OSP500L-G Programming Manual, Publication No. 2452-E-R5 | `VDIN[801-812]` | 1 | is_a | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp5000l-g | Okuma CNC Systems OSP5000L-G/OSP500L-G Programming Manual, Publication No. 2452-E-R5 | `VDIN[821-832]` | 1 | is_a | in-process/post-process gauging data variable (measured results, gauging offsets and counters), dropped as a whole subject |
| okuma-osp5020m | Okuma OSP5020M/OSP500M-G Programming Manual, Pub. No. 3336-E-R3 (ME33-002-R4) | `VNUM` | 1 | is_a | gauging judgement/number variable written for measured-result printout |
| okuma-osp5020m | Okuma OSP5020M/OSP500M-G Programming Manual, Pub. No. 3336-E-R3 (ME33-002-R4) | `VOK1` | 1 | is_a | gauging judgement/number variable written for measured-result printout |
| okuma-osp5020m | Okuma OSP5020M/OSP500M-G Programming Manual, Pub. No. 3336-E-R3 (ME33-002-R4) | `VOK2` | 1 | is_a | gauging judgement/number variable written for measured-result printout |
| okuma-osp5020m | Okuma OSP5020M/OSP500M-G Programming Manual, Pub. No. 3336-E-R3 (ME33-002-R4) | `VSPSB` | 1 | is_a | spec code of the OEM measuring/probing maker-subprogram packages |

Dropped as a whole source: the probe vendor's tool-setting probe software manual for Okuma controls (the only source of renishaw-okuma, 106 verified facts). The Okuma programming manuals have no separate measuring chapters, so the gauging content was dropped by subject: the in-process and post-process gauging data variables (VXM*, VEX*, VIMDX/VIMDZ, VCEJM, VCNGC, VMCN, VTLNG, the OSP5000L-G gauging VDIN inputs), the gauging judgement/number variables for measured-result printout (VOK1, VOK2, VNUM), the spec code of the OEM measuring maker-subprogram packages (VSPSB), the gauging data-transfer M-codes (E100L M17/M18, P200L M17) and the two P300 gauging-option alarms. Kept on purpose as control behaviour: Okuma G31 skip and the lathe G30 skip cycle with its feedrate parameters, G22 torque skip, the skip/sensor contact position variables (VSKP*, VSAP*, VSCC*, VSN*), touch-sensor and touch-setter M-codes, tool breakage detection G194/G195, the laser interferometer M-codes; PlanetCNC G31/G38.x and its probe settings; the RichAuto tool-sensor (C.A.D.) setting functions; Ruida contact focus. No exported fact names a probe vendor.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_6.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| okuma-osp-e100l | 261 |
| okuma-osp-e100m | 200 |
| okuma-osp-p200l | 226 |
| okuma-osp-p200m | 146 |
| okuma-osp-p300 | 47 |
| okuma-osp-u100l | 305 |
| okuma-osp5000l-g | 188 |
| okuma-osp5020m | 271 |
| planetcnc | 28 |
| prototrak | 49 |
| renishaw-okuma | 10 |
| richauto | 14 |
| ruida-rdc6445g | 12 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan of every exported subject, qualifier, object and note found no local paths, hosts, e-mail addresses, personal names, library terms or URLs, so no exception or extra reword was needed.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| okuma-osp-e100l | `LE33-011-R2` | Okuma CNC Systems OSP-E100L Programming Manual, Pub. No. 4283-E (LE33-011-R2) | 2nd Edition, Jan. 2000 |  |
| okuma-osp-e100m | `ME33-015-R5` | Okuma CNC System OSP-E100M/OSP-E10M Programming Manual, Pub. No. 4292-E-R3 (ME33-015-R5) | 5th Edition, Aug. 2002 |  |
| okuma-osp-p200l | `LE33-013-R3` | Okuma CNC System OSP-P200L/P20L, OSP-P200L-R/P20L-R Programming Manual, Pub. No. 5238-E-R2 (LE33-013-R3) | 3rd Edition, Aug. 2007 |  |
| okuma-osp-p200m | `ME33-018-R10` | Okuma CNC System OSP-P200M/P200MA/P20M, OSP-P200M-R/P200MA-R/P20M-R Programming Manual, Pub. No. 5228-E-R9 (ME33-018-R10) | 10th Edition, Oct. 2010 |  |
| okuma-osp-p300 | `LE37-006-R1` | Okuma CNC System OSP-P300S/P300L Alarm & Error List, Pub. No. 5921-E (LE37-006-R1) | 1st Edition, Nov. 2011 |  |
| okuma-osp-p300 | `LE61-621-R1` | Okuma CNC System OSP-P300S MACTURN 250/350 80/120-Tool Magazine Specification Instruction Manual, Pub. No. 6226-E (LE61-621-R1) | 1st Edition, Feb. 2013 |  |
| okuma-osp-u100l | `EEC4-102-R1` | Okuma CNC Systems OSP-U100/OSP-U10 Maintenance Manual, Pub. No. EEC4-102-R1 | 1st Edition, Oct. 1998 | scanned copy; title from the cover text |
| okuma-osp-u100l | `EEL1-102-R1` | Okuma CNC Systems OSP-U100L/OSP-U10L Additional Functions Instruction Manual, Pub. No. EEL1-102-R1 | 1st Edition, Oct. 1998 | scanned copy; title from the cover text |
| okuma-osp-u100l | `EEL2-101-R1` | Okuma CNC Systems OSP-U100L/OSP-U10L Operation Manual, Pub. No. EEL2-101-R1 | 1st Edition, Oct. 1998 | scanned copy; title from the cover text |
| okuma-osp-u100l | `EEL3-101-R1` | Okuma CNC Systems OSP-U100L/OSP-U10L Programming Manual, Pub. No. EEL3-101-R1 | 1st Edition, Oct. 1998 | scanned copy; title from the cover text |
| okuma-osp-u100l | `EEL7-101-R1` | Okuma CNC Systems OSP-U100L/OSP-U10L Alarm & Error List, Pub. No. EEL7-101-R1 | 1st Edition, Oct. 1998 | scanned copy; title from the cover text |
| okuma-osp5000l-g | `2452-E-R5` | Okuma CNC Systems OSP5000L-G/OSP500L-G Programming Manual, Publication No. 2452-E-R5 | 5th Edition, May 1987 | scanned copy; title from the cover text |
| okuma-osp5020m | `3336-E-R3` | Okuma OSP5020M/OSP500M-G Programming Manual, Pub. No. 3336-E-R3 (ME33-002-R4) | 4th Edition | scanned copy; title from the cover text |
| okuma-osp5020m | `ME51-019-R6` | Okuma CNC Systems OSP5020M/OSP500M-G Special Function Manual (No. 2), ME51-019-R6 (Pub. No. 3295-E) | 6th Edition | scanned copy; title from the cover text |
| okuma-osp5020m | `ME51-021-R4` | Okuma CNC Systems OSP5020M/OSP500M-G Special Function Manual (No. 1), ME51-021-R4 (Pub. No. 3294-E) | 4th Edition | scanned copy; title from the cover text |
| planetcnc | `PlanetCNC-gcodes` | CNC.Zone: G-Codes (PlanetCNC TNG) |  | web page; pdf_page is 1 |
| planetcnc | `PlanetCNC-mcodes` | CNC.Zone: M-Codes (PlanetCNC TNG) |  | web page; pdf_page is 1 |
| planetcnc | `PlanetCNC-order-of-execution` | CNC.Zone: Order of execution (PlanetCNC TNG) |  | web page; pdf_page is 1 |
| planetcnc | `PlanetCNC-other-codes` | CNC.Zone: Other Codes (PlanetCNC TNG) |  | web page; pdf_page is 1 |
| planetcnc | `PlanetCNC-owords` | CNC.Zone: O-Words (PlanetCNC TNG) |  | web page; pdf_page is 1 |
| planetcnc | `PlanetCNC-parameters` | CNC.Zone: Parameters (PlanetCNC TNG) |  | web page; pdf_page is the index of the page part read |
| prototrak | `ProtoTRAK-M2-PN20263-v102997` | Southwestern Industries ProtoTRAK M2 Programming, Operating & Care Manual, P/N 20263 | Version 102997 |  |
| prototrak | `ProtoTRAK-SMX-PN25049-v032006` | XYZ Turret Mill ProtoTRAK SMX CNC Safety, Programming, Operating, & Care Manual, P/N 25049 | Version 032006 | UK distributor (XYZ Machine Tools) edition |
| renishaw-okuma | `H-2000-6549-0C` | Renishaw Programming manual H-2000-6549-0C: EasySet software for Okuma E100, U100, P100, P200 and P300 controllers | 0C | probe-vendor probing software manual; dropped whole (clean room) |
| richauto | `A11E-Users-Manual-2016` | RichAuto AutoNow A1X Motion Control System Manual (A11, A12, A15, A18) |  | no part number or edition printed |
| ruida-rdc6445g | `Ruida-RDC6445G-S-UM-V1.6` | RuiDa Technology RDC6445G/S Control System Manual |  | no part number or edition printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide.

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| okuma-osp-e100l | 109 | 0 | 109 |
| okuma-osp-e100m | 88 | 0 | 88 |
| okuma-osp-p200l | 95 | 0 | 95 |
| okuma-osp-p200m | 78 | 0 | 78 |
| okuma-osp-p300 | 177 | 0 | 177 |
| okuma-osp-u100l | 342 | 0 | 342 |
| okuma-osp5000l-g | 51 | 0 | 51 |
| okuma-osp5020m | 91 | 0 | 91 |
| planetcnc | 0 | 0 | 0 |
| prototrak | 3 | 0 | 3 |
| renishaw-okuma | 0 | 0 | 0 |
| richauto | 0 | 0 | 0 |
| ruida-rdc6445g | 7 | 0 | 7 |

Alarm numbers in notes. The Okuma Alarm & Error Lists (P300 `5921-E`, U100L `EEL7-101-R1`) and the other Okuma manuals gave control behaviour with the alarm number of the error it raises. A complete set of (alarm number, condition) pairs is what this section holds out, so the alarm number was removed from every `note` and `object` of the eight Okuma controls (about 300 fields). The behaviour stays, for example "G36 requires J", with "raises an alarm". Alarm level letters (A to D) stay, as they are the control's own severity classes. Six more facts whose subject is an alarm number were held out: one on P300 (`2257 ...`, p320) and five on U100L (`ALARM-A 1272`, `ALARM-A 1273`, `ALARM-C 3232`, pp36-37). The number of such alarm numbers left in `data/` is 0, and `crates/ncfacts/tests/data_batch_6.rs` checks it.

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_6.rs`).
