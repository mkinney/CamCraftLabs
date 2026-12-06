# ncfacts full export, batch 2/7: audit

Audit of batch 2 of the full ncfacts export (CamCraftLabs#2): 13 controls, `cincinnati-hawk-fanuc`, `cnc46208-lathe`, `emco-winnc-fanuc0-mc`, `emco-winnc-fanuc0-tc`, `emco-winnc-fanuc21-mb`, `emco-winnc-fanuc21-tb`, `fagor-8035t`, `fagor-8037m`, `fagor-8037t`, `fagor-8055m`, `fagor-8055t`, `fagor-8065`, `fagor-8070`. The rules are the pilot's ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`docs/decisions/2-ncfacts-schema.md`](../decisions/2-ncfacts-schema.md)). Every extracted fact of these controls went through the checks below. Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held-out facts are listed by key and page only in [`batch-2-held.md`](batch-2-held.md).

## Summary

| control | extracted | verified=yes | exported | note reworded | object reworded | note dropped | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cincinnati-hawk-fanuc | 500 | 463 | 400 | 3 | 2 | 0 | 37 | 62 | 1 | 0 | 0 | 0 |
| cnc46208-lathe | 443 | 405 | 367 | 1 | 0 | 0 | 38 | 0 | 38 | 0 | 0 | 0 |
| emco-winnc-fanuc0-mc | 338 | 288 | 262 | 2 | 2 | 0 | 50 | 0 | 26 | 0 | 0 | 0 |
| emco-winnc-fanuc0-tc | 453 | 419 | 384 | 0 | 3 | 0 | 34 | 0 | 35 | 0 | 0 | 0 |
| emco-winnc-fanuc21-mb | 309 | 277 | 252 | 2 | 3 | 0 | 32 | 0 | 25 | 0 | 0 | 0 |
| emco-winnc-fanuc21-tb | 460 | 406 | 401 | 1 | 2 | 0 | 54 | 0 | 5 | 0 | 0 | 0 |
| fagor-8035t | 1493 | 1393 | 1337 | 1 | 4 | 0 | 100 | 0 | 56 | 0 | 0 | 0 |
| fagor-8037m | 1413 | 1288 | 1249 | 12 | 12 | 0 | 125 | 0 | 39 | 0 | 0 | 0 |
| fagor-8037t | 1348 | 1220 | 1170 | 7 | 3 | 0 | 128 | 0 | 50 | 0 | 0 | 0 |
| fagor-8055m | 2325 | 2141 | 1702 | 12 | 14 | 0 | 184 | 385 | 54 | 0 | 0 | 0 |
| fagor-8055t | 2229 | 2005 | 1793 | 7 | 4 | 0 | 224 | 144 | 68 | 0 | 0 | 0 |
| fagor-8065 | 2807 | 2514 | 2453 | 11 | 4 | 0 | 293 | 16 | 45 | 0 | 0 | 0 |
| fagor-8070 | 2400 | 2138 | 2106 | 22 | 6 | 0 | 262 | 16 | 16 | 0 | 0 | 0 |
| **total** | **16518** | **14957** | **13876** | **81** | **59** | **0** | **1561** | **623** | **458** | **0** | **0** | **0** |

*extracted*: all facts of the control before the audit. *exported*: lines in `data/ncfacts/<control>.jsonl`. *held: bulk list*: alarm/message-list facts kept out of `data/` (e). *held: no public source*: facts from a source with no public title or part number (f). *held: no page text*: the cited page has no text layer, so the copied-wording check could not run (g). *dropped: duplicate*: two facts that became the same claim after mapping sources to public titles.

## a. Wording (no copied text)

Same method as the pilot: `note` and `object` lower-cased, punctuation removed, split into words; a run of **8 or more consecutive words** that also occurs in the cited page (PDF: the page and its two neighbours; web sources: the whole document) flags the field. Flagged fields were rewritten in our own words; a note whose meaning was not clear was dropped and the fact kept. The whole export was then checked again.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| cincinnati-hawk-fanuc | 1 | 1 | 0 | 3 | 2 | 0 |
| cnc46208-lathe | 1 | 1 | 0 | 1 | 0 | 0 |
| emco-winnc-fanuc0-mc | 4 | 2 | 2 | 2 | 2 | 0 |
| emco-winnc-fanuc0-tc | 3 | 0 | 3 | 0 | 3 | 0 |
| emco-winnc-fanuc21-mb | 5 | 2 | 3 | 2 | 3 | 0 |
| emco-winnc-fanuc21-tb | 3 | 1 | 2 | 1 | 2 | 0 |
| fagor-8035t | 5 | 1 | 4 | 1 | 4 | 0 |
| fagor-8037m | 22 | 12 | 12 | 12 | 12 | 0 |
| fagor-8037t | 10 | 7 | 3 | 7 | 3 | 0 |
| fagor-8055m | 24 | 12 | 14 | 12 | 14 | 0 |
| fagor-8055t | 11 | 7 | 4 | 7 | 4 | 0 |
| fagor-8065 | 15 | 11 | 4 | 11 | 4 | 0 |
| fagor-8070 | 28 | 22 | 6 | 22 | 6 | 0 |

Most flagged fields were address-letter lists of canned cycles and the fixed Fagor axis order X to C. Unordered letter lists were re-sorted alphabetically; the fixed axis order is kept but written in its three groups (X, Y, Z, then U, V, W, then A, B, C); long statement formats (Fagor #CS/#ACS, #CAM, #HSC, #SYNC) were described by their fields instead of copying the syntax line. No note was dropped.

Re-check of the final export: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or CAM post processors of other vendors, no probing-macro code (Renishaw, FANUC or other), and no measuring-cycle/probing-macro sources. A probing or measuring cycle is dropped by subject with all its predicates. The controls' own probe/skip G-codes are control behaviour and stay.

Whole sources dropped: none.

Whole subjects dropped (every predicate; the source stays):

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#522` | 3 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#523` | 1 | is_a | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#524` | 2 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#525` | 2 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#526` | 2 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#527` | 2 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#529` | 1 | is_a | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#530` | 3 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `#531` | 2 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124` | 16 | alarm_if, cancels, conflicts_with, is_a, needs_decimal_point, note, same_block, takes_word | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 B` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 C` | 2 | same_block, word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 H` | 2 | limit, word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 M` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 T` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 U` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 W` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 X` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G124 Z` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G125` | 7 | alarm_if, cancels, conflicts_with, is_a, needs_decimal_point, note, same_block | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G125 R` | 1 | word_meaning | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `O9011` | 3 | is_a, limit, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `O9012` | 3 | is_a, note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `toolsetter` | 1 | note | Renishaw tool-setting-arm macro package (O9011/O9012), probing macro content |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE` | 8 | is_a, modal, note, requires_word, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1` | 26 | is_a, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 B` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 C` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 D` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 E` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 I` | 4 | note, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 J` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 K` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 L` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 M` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 N` | 1 | note | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 S` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 U` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 V` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 W` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 1 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10` | 23 | is_a, note, requires_word, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 B` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 D` | 3 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 E` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 F` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 H` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 I` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 J` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 K` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 L` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 Q` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 T` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 10 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11` | 21 | is_a, note, requires_word, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 B` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 D` | 3 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 E` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 F` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 H` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 J` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 K` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 L` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 Q` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 T` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 11 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12` | 22 | alarm_if, is_a, note, requires_word, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 B` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 E` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 F` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 H` | 2 | alarm_if, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 U` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 V` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 W` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 12 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2` | 17 | alarm_if, is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 E` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 H` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 J` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 2 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3` | 15 | alarm_if, is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 C` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 D` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 K` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 L` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 3 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 4` | 11 | alarm_if, is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 4 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 4 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 4 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 4 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 4 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 5` | 11 | alarm_if, is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 5 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 5 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 5 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 5 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 5 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 6` | 11 | alarm_if, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 6 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 6 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 6 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 6 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 6 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7` | 17 | alarm_if, is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7 K` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 7 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8` | 14 | is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 C` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 E` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 H` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 J` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 8 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9` | 14 | is_a, limit, note, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 B` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 C` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 E` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 H` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 J` | 2 | limit, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBE 9 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `TIPPRB` | 1 | is_a | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE` | 10 | is_a, modal, note, requires_word, same_block, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1` | 32 | alarm_if, is_a, limit, note, requires_word, same_block, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 B` | 3 | limit, unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 J` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 U` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 V` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 W` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 Y` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 1 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2` | 20 | alarm_if, is_a, limit, note, requires_word, same_block, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2 B` | 3 | limit, unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2 U` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2 W` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2 X` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 2 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 3` | 18 | alarm_if, limit, note, requires_word, same_block, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 3 B` | 3 | limit, unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 3 D` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 3 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 3 X` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 3 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 4` | 18 | alarm_if, limit, note, requires_word, same_block, takes_word | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 4 B` | 3 | limit, unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 4 D` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 4 F` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 4 X` | 2 | unit_of, word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PROBE 4 Z` | 1 | word_meaning | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `TIPPRB` | 1 | is_a | PROBE probing/measuring canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 1` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 10` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 11` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 12` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 2` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 3` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 4` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 5` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 6` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 7` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 8` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8065 | Fagor CNC 8065 Programming Manual | `#PROBE 9` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 1` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 10` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 11` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 12` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 2` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 3` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 4` | 2 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 5` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 6` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 7` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 8` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |
| fagor-8070 | Fagor CNC 8070 Programming Manual | `#PROBE 9` | 1 | is_a | #PROBE probing canned cycles (tool calibration, part measurement), probing cycle |

Single facts dropped (the source stays):

| control | source | subject | predicate | reason |
|---|---|---|---|---|
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G65` | note | G65 call of the Renishaw tool-setting macros (probing macro package) |
| cincinnati-hawk-fanuc | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 | `G65` | note | G65 call of the Renishaw tool-setting macros (probing macro package) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `M19TYPE` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBMOD` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBMOD` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBXMAX` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBXMAX` | note | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBXMIN` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBXMIN` | note | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBYMAX` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBYMAX` | note | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBYMIN` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBYMIN` | note | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBZMAX` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBZMAX` | note | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBZMIN` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PRBZMIN` | note | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `PROBERR` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055m | Fagor CNC 8055 M and EN models Programming Manual | `probing` | note | overview of the PROBE probing canned cycles |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PRBXMAX` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PRBXMIN` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PRBYMAX` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PRBYMIN` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PRBZMAX` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |
| fagor-8055t | Fagor CNC 8055 T model Programming Manual | `PRBZMIN` | parameter_controls | fact from the PROBE probing canned-cycle chapter (cycle parameters and settings) |

Dropped by subject: the Cincinnati Hawk tool-setting-arm macro package (the reserved O9011/O9012 tool-setting programs, the G124/G125 calls of them with their address words, and the calibration variables #522-#531), the Fagor 8055 M/T PROBE canned cycles (every PROBE n subject, the PROBE call itself and the TIPPRB cycle-number variable, plus all facts on the pages of the probing canned-cycle chapter), and the Fagor 8065/8070 #PROBE n cycle entries. Kept on purpose as control behaviour: the controls' own probing moves (Fagor G75/G76, 8065/8070 G100-G104, FANUC G31 skip), probe-input selection and status variables (SELPRO, PRBST, #SELECT PROBE, V.G.ACTIVPROBE and the V.A.*MEAS* variables; PRBMOD and PROBERR only where described outside the 8055 probing-cycle chapter), the Hawk tool-setting-arm M-codes M44/M45 and HPA interlock (notes reworded to drop the probe vendor's name), and the list of reserved program numbers. Fagor #CAM/#TCAM statements are electronic cams, not CAM software, and stay.

No exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS (checked by the export script and by `crates/ncfacts/tests/data_batch_2.rs`).

## c. Unverified

Every fact with `verified` other than `yes` was dropped.

| control | dropped |
|---|---|
| cincinnati-hawk-fanuc | 37 |
| cnc46208-lathe | 38 |
| emco-winnc-fanuc0-mc | 50 |
| emco-winnc-fanuc0-tc | 34 |
| emco-winnc-fanuc21-mb | 32 |
| emco-winnc-fanuc21-tb | 54 |
| fagor-8035t | 100 |
| fagor-8037m | 125 |
| fagor-8037t | 128 |
| fagor-8055m | 184 |
| fagor-8055t | 224 |
| fagor-8065 | 293 |
| fagor-8070 | 262 |

## d. Private data

All exported text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, document-library collection names and ids, and long hashes. The private scan found no local paths, hosts, e-mail addresses, personal names or library terms in the exported fields of this batch.

Source ids: the extraction's internal document ids are replaced by the public title and part number. Mapping:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| cincinnati-hawk-fanuc | `91203597B001` | Cincinnati Hawk Turning Center Model 150/200/250 with FANUC Series 21i CNC Control, Operating/Programming Supplement, Publication No. 91203597B001 |  |  |
| cnc46208-lathe | `CNC46208-Lathe-Programming` | CNC46208 Lathe Control System Programming Manual (SALECNC) |  | no part number or edition printed; title and publisher from the cover |
| emco-winnc-fanuc0-mc | `EMCO-EN1801-I-Fanuc0MC` | EMCO WinNC GE Fanuc Series 0-MC Software description, Ref.No. EN 1801 | I 2003-7 |  |
| emco-winnc-fanuc0-tc | `EMCO-EN1802-H-Fanuc0TC` | EMCO WinNC GE Fanuc Series 0-TC Software description, Ref.No. EN 1802 | H 2003-7 |  |
| emco-winnc-fanuc21-mb | `EMCO-EN1901-C-Fanuc21MB` | EMCO WinNC GE Fanuc Series 21 MB Software description, Ref.No. EN 1901 | C 2003-7 |  |
| emco-winnc-fanuc21-tb | `EMCO-EN1902-C-Fanuc21TB` | EMCO WinNC GE Fanuc Series 21 TB Software description, Ref.No. EN 1902 | C 2003-7 |  |
| fagor-8035t | `Fagor-8035T-Prg-0901` | Fagor CNC 8035 T model Programming Manual | Ref. 0901 (Soft V16.1x) |  |
| fagor-8037m | `Fagor-8037M-Prg-1310` | Fagor CNC 8037 M model Programming Manual | Ref. 1310 (Soft V01.4x) |  |
| fagor-8037t | `Fagor-8037T-Prg-1310` | Fagor CNC 8037 T model Programming Manual | Ref. 1310 (Soft V01.4x) |  |
| fagor-8055m | `Fagor-8055i-M-Prg-1310` | Fagor CNC 8055 M and EN models Programming Manual | Ref. 1310 (Soft V01.4x) |  |
| fagor-8055t | `Fagor-8055i-T-Prg-1310` | Fagor CNC 8055 T model Programming Manual | Ref. 1310 (Soft V01.4x) |  |
| fagor-8065 | `Fagor-8065-Prg-1309` | Fagor CNC 8065 Programming Manual | Ref. 1309 |  |
| fagor-8065 | `Fagor-8065-T-Cycles-1209` | Fagor CNC 8065 Canned Cycles (T model) | Ref. 1209 |  |
| fagor-8070 | `Fagor-8070-Prg-1309` | Fagor CNC 8070 Programming Manual | Ref. 1309 |  |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Rule: predicates `alarm_if`, `has_alarm`, `message`, or a subject that is itself an alarm/error number. They go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot); for the others they are held out and listed by key and page for the owner to decide.

| control | bulk-list facts | in data/ | held out |
|---|---|---|---|
| cincinnati-hawk-fanuc | 1 | 0 | 1 |
| cnc46208-lathe | 38 | 0 | 38 |
| emco-winnc-fanuc0-mc | 26 | 0 | 26 |
| emco-winnc-fanuc0-tc | 35 | 0 | 35 |
| emco-winnc-fanuc21-mb | 25 | 0 | 25 |
| emco-winnc-fanuc21-tb | 5 | 0 | 5 |
| fagor-8035t | 56 | 0 | 56 |
| fagor-8037m | 39 | 0 | 39 |
| fagor-8037t | 50 | 0 | 50 |
| fagor-8055m | 54 | 0 | 54 |
| fagor-8055t | 68 | 0 | 68 |
| fagor-8065 | 45 | 0 | 45 |
| fagor-8070 | 16 | 0 | 16 |

## f. Sources with no public title

None: every source of this batch has a public title or part number.

## g. Cited pages with no text

A fact whose cited page (PDF) or document (web) has no text layer in the local library cannot be checked for copied wording, so it is held out. None in this batch.

## Reproduce

The export and audit scripts read the private extraction and the user's own document library (kb), so they are not in this repository. The committed data is checked by `cargo test -p ncfacts` (schema, key rules, sort order, duplicates, and the pinned counts in `crates/ncfacts/tests/data_batch_2.rs`).
