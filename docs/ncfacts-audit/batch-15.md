# ncfacts export of the later knowledge-graph batches, batch 15: audit

Audit of batch 15 (CamCraftLabs#539), 7 controls: `fanuc-0if-mc`, `fanuc-30i-mc`, `sinumerik-808d-mill`, `sinumerik-808d-turn`, `sinumerik-828d-mill`, `sinumerik-840d`, `tormach-pathpilot`. Batches are numbered after batches 1-11. The rules are the ones of batches 1-11, with the fixes of their reviews ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`batch-11.md`](batch-11.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held facts and earlier lines that left `data/` are in [`batch-15-held.md`](batch-15-held.md).

## Summary

| control | extracted | verified=yes | exported | of which unchanged | of which new | of which restated rule claims | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate | dropped at an earlier review |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| fanuc-0if-mc | 2888 | 1599 | 1482 | 468 | 997 | 17 | 1289 | 0 | 131 | 0 | 0 | 3 | 0 |
| fanuc-30i-mc | 2957 | 2743 | 2595 | 2124 | 471 | 0 | 214 | 0 | 148 | 0 | 0 | 0 | 0 |
| sinumerik-808d-mill | 2126 | 2011 | 1954 | 1486 | 468 | 0 | 115 | 0 | 57 | 0 | 0 | 0 | 0 |
| sinumerik-808d-turn | 1996 | 1853 | 1804 | 1409 | 395 | 0 | 143 | 0 | 49 | 0 | 0 | 0 | 0 |
| sinumerik-828d-mill | 9066 | 6930 | 6399 | 351 | 6048 | 0 | 2136 | 439 | 83 | 0 | 0 | 9 | 0 |
| sinumerik-840d | 16888 | 15424 | 12574 | 8855 | 3716 | 3 | 1464 | 2119 | 268 | 462 | 0 | 4 | 0 |
| tormach-pathpilot | 1960 | 1737 | 1679 | 1170 | 509 | 0 | 223 | 58 | 0 | 0 | 0 | 0 | 0 |
| **total** | **37881** | **32297** | **28487** | **15863** | **12604** | **20** | **5584** | **2616** | **736** | **462** | **0** | **16** | **0** |

Each control was exported again in full. A fact that the knowledge graph holds unchanged since its last export keeps its committed line (*unchanged*), so the rewordings and drops of the earlier reviews stay. All other facts went through sections a to g as *new*. *Restated rule claims* are lines that were written from the hand-written nc-lint rules (CamCraftLabs#8 and #125), not from the graph; they stay.

## a. Wording (no copied text)

A run of **8 or more consecutive words** of `note` or `object` that also occurs on the cited page (PDF: the page and its neighbours; web sources: the whole document) flags a new fact. Flagged fields, and fields that named an alarm number, were rewritten in our own words.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| fanuc-0if-mc | 18 | 15 | 3 | 15 | 3 | 0 |
| fanuc-30i-mc | 36 | 24 | 13 | 24 | 13 | 0 |
| sinumerik-808d-mill | 8 | 4 | 4 | 4 | 4 | 0 |
| sinumerik-808d-turn | 29 | 16 | 13 | 16 | 13 | 0 |
| sinumerik-828d-mill | 171 | 116 | 63 | 117 | 64 | 0 |
| sinumerik-840d | 99 | 67 | 34 | 67 | 34 | 0 |
| tormach-pathpilot | 5 | 4 | 1 | 5 | 1 | 0 |

Most flagged fields were parameter lists, address lists and sentences close to the manual, or named an alarm number. Lists were written as a count with the first and last word; alarm numbers were removed and the behaviour kept. One further fact was reworded because its return values read like alarm numbers.

Re-check of the 12604 new lines: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or other CAM post processors, no probing-macro code and no measuring-cycle sources. A probing or measuring cycle is dropped by subject. The controls' own probe and skip G-codes are control behaviour and stay.

The SINUMERIK 840D sl measuring cycles manual was dropped whole, and the new post-writing advice from the Tormach post-processor guidelines was dropped fact by fact. In the SINUMERIK 828D programming manual the built-in measuring cycles and the parameters and setting data of measuring were dropped by subject. Kept as control behaviour: skip and probe G-codes, the measuring instructions of the NC language and their system variables, automatic tool length measurement, probe on/off M codes and macro call parameters.

Dropped as decided by an earlier export (listed in the audit of that batch): `sinumerik-840d` 1546, `tormach-pathpilot` 54.

New drops of this export:

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE150` | 11 | note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE961` | 3 | is_a, note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE971` | 41 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE973` | 31 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE974` | 19 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE976` | 11 | note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE977` | 8 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE978` | 5 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE978 S_MVAR` | 5 | word_meaning | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE979` | 32 | is_a, note, takes_word, word_meaning | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE982` | 21 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE982 S_EVNUM` | 1 | limit | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE982 S_KNUM` | 1 | word_meaning | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE982 S_MVAR` | 7 | note, word_meaning | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE982 _DMODE` | 2 | word_meaning | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE994` | 39 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE995` | 12 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE996` | 19 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE9960` | 13 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE997` | 24 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `CYCLE998` | 37 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54615` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54617` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54618` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54619` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54620` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54621` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54622` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD54760` | 4 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `SD55740` | 1 | parameter_controls | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_CPA` | 1 | word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_CPO` | 1 | word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_DLNUM` | 2 | note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_EVNUM` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_FA` | 2 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_ID` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_INCA` | 1 | word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_K` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_KNUM` | 3 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_KNUM1` | 12 | limit, note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_MA` | 3 | limit, note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_MCBIT` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_MD` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_MVAR` | 4 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_NMSP` | 6 | limit, note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_PRNUM` | 6 | limit, note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_SETV` | 3 | note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_SETV0` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_SETV1` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_STA1` | 2 | note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_SZA` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_SZO` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TDIF` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TLL` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TMV` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TNAME` | 3 | note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TSA` | 2 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TUL` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_TZL` | 2 | note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_XM` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `S_YM` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `_AMODE` | 4 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `_DMODE` | 5 | note, word_meaning | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `_DP` | 1 | note | parameter or setting data of the measuring cycles |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `measuring cycle` | 2 | is_a, note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `measuring cycle call` | 1 | note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `tool measurement` | 1 | note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `tool measurement result` | 1 | note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `workpiece measurement` | 1 | note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-828d-mill | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | `workpiece measurement result` | 1 | note | built-in measuring cycle, dropped as a whole subject |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `$TC_DP21 length 1 basic dimension` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `$TC_DP22 length 2 basic dimension` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `$TC_DP6 radius` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `3D probe` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CUST_MEACYC` | 3 | is_a, note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116` | 4 | is_a, note, takes_word | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[0]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[10]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[11]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[12]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[1]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[2]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[3]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[4]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[5]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[6]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[7]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[8]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _CAL[9]` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE116 _MODE` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE119` | 9 | is_a, note, takes_word | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE119 _REFRAME` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE119 _RES` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150` | 3 | takes_word | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PATH` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PICT` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PICT TENS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PICT UNITS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PROT` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PROT HUNDREDS` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PROT TEN THOUSANDS` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PROT TENS` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PROT THOUSANDS` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE150 S_PROT UNITS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_ID` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_INCA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MCBIT` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MVAR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MVAR HUNDREDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MVAR TEN THOUSANDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MVAR TENS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MVAR THOUSANDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_MVAR UNITS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_NMSP` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV0` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV4` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV5` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV6` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV7` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV8` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_SETV9` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 S_STA1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 _AMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE961 _DMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971` | 4 | note, takes_word | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_KNUM` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MA` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MA UNITS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR HUNDRED THOUSANDS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR HUNDREDS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR ONE MILLION` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR TEN THOUSANDS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR TENS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR THOUSANDS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_MVAR UNITS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE971 S_PRNUM` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973` | 5 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_CALNUM` | 3 | note, parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MCBIT` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MD` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MVAR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MVAR ONE MILLION` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MVAR THOUSANDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_MVAR UNITS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_NMSP` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_SETV` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 S_VMS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 _AMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE973 _DMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974` | 5 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974 S_KNUM TEN THOUSANDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974 S_KNUM THOUSANDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974 S_MVAR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974 S_MVAR HUNDREDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974 S_MVAR TEN THOUSANDS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE974 S_MVAR UNITS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976` | 3 | is_a, note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_MA` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_MD` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_MVAR` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_MVAR thousands` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_MVAR units` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_SETV` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_SETV0` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_STA1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 S_VMS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 _AMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE976 _DMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977` | 5 | note, takes_word | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977 S_MVAR` | 2 | limit, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977 S_MVAR HUNDREDS` | 4 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977 S_MVAR TEN THOUSANDS` | 2 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977 S_MVAR TENS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977 S_MVAR THOUSANDS` | 3 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE977 S_MVAR UNITS` | 6 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978 S_KNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978 S_KNUM ten-thousands` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978 S_KNUM thousands` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978 S_MVAR hundreds` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978 S_MVAR ten-thousands` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE978 S_MVAR units` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE979` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE979 S_MVAR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE982` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_KNUM` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_KNUM1` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_MA` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_MVAR` | 3 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_NMSP` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_PRNUM` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_SETV` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_SZA` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_SZO` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE994 S_TNAME` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_DZ` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_FA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_INCA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_KNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_MCBIT` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_MVAR` | 5 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_NMSP` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_SETV0` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_SETV1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_SETV2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_TUL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 S_TZL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 _AMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE995 _DMODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE996` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE996 S_MVAR` | 5 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE996 S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE996 S_TC` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960` | 2 | is_a, note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_CMEA_RA1` | 2 | limit, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_END_RA1` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_END_RA2` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_MVAR` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_MVAR HUNDREDS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_MVAR TENTHOUSANDS` | 2 | note, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_MVAR THOUSANDS` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_POS_RA2` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_PRNUM` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_SETV` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_SETV1` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_SETV2` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_START_RA1` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_START_RA2` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE9960 S_TNAME` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE997` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_ID` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_INCA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_MA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_MVAR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_NMSP` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_STA1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYCLE998 S_TSA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYC_JM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYC_JMA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `CYC_JMC` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle100` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle101` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle105` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle106` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle107` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle108` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle113` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle118` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `Cycle972` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `DFA` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `E_SP_NPV` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `G17` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `G18 tool type 5xy` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `G19` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `G40` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `G700` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `G710` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `GUD5` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `GUD5 GUD6 GUD7_MC` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `GUD6` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `GUD7` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `GUD7_MC` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `L probe` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 18080 $MN_MM_TOOL_MANAGEMENT_MASK` | 1 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 18108 $MN_MM_NUM_SUMCORR` | 1 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51609 $MNS_MEA_INPUT_TOOL_PROBE_SUB` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51614 $MNS_MEA_PROBE_LENGTH_RELATE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51616 $MNS_MEA_CAL_MONITORING` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51755 $MNS_J_MEA_MEASURING_FEED` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51774 $MNS_J_MEA_T_PROBE_TYPE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51776 $MNS_J_MEA_T_PROBE_ALLOW_AX_DIR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51778 $MNS_J_MEA_T_PROBE_DIAM_LENGTH` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51782 $MNS_J_MEA_T_PROBE_T_EDGE_DIST` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 51787 $MNS_J_MEA_T_PROBE_MEASURE_FEED` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD 52605 $MCS_MEA_TURN_CYC_SPECIAL_MODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD10050 $MN_SYSCLOCK_CYCLE_TIME` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD10070 $MN_IPO_SYSCLOCK_TIME_RATIO` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD13231 MEAS_PROBE_OFFSET` | 1 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD32200 $MA_POSCTRL_GAIN` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD32300 $MA_MAX_AX_ACCEL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD51740 $MNS_MEA_FUNCTION_MASK` | 1 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `MD52201 $MCS_TECHNOLOGY_EXTENSION` | 2 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54600 $SNS_MEA_WP_BALL_DIAM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54625 $SNS_MEA_TP_TRIG_MINUS_DIR_AX1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54626 $SNS_MEA_TP_TRIG_PLUS_DIR_AX1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54627 $SNS_MEA_TP_TRIG_MINUS_DIR_AX2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54628 $SNS_MEA_TP_TRIG_PLUS_DIR_AX2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54629 $SNS_MEA_TP_TRIG_MINUS_DIR_AX3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54630 $SNS_MEA_TP_TRIG_PLUS_DIR_AX3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54640 $SNS_MEA_TPW_TRIG_MINUS_DIR_AX1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54641 $SNS_MEA_TPW_TRIG_PLUS_DIR_AX1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54642 $SNS_MEA_TPW_TRIG_MINUS_DIR_AX2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54643 $SNS_MEA_TPW_TRIG_PLUS_DIR_AX2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54644 $SNS_MEA_TPW_TRIG_MINUS_DIR_AX3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54645 $SNS_MEA_TPW_TRIG_PLUS_DIR_AX3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54655 $SNS_MEA_REPEAT_ACTIVE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54656 $SNS_MEA_REPEAT_WITH_M0` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54657 $SNS_MEA_TOL_ALARM_SET_M0` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54659 $SNS_MEA_TOOL_MEASURE_RELATE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54660 $SNS_MEA_PROBE_BALL_RAD_IN_TOA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54760 $SNS_MEA_FUNCTION_MASK_PIECE` | 1 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54798 $SNS_J_MEA_FUNCTION_MASK_PIECE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 54799 $SNS_J_MEA_FUNCTION_MASK_TOOL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55600 $SCS_MEA_COLLISION_MONITORING` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55602 $SCS_MEA_COUPL_SPIND_COORD` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55604 $SCS_MEA_SPIND_MOVE_DIR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55606 $SCS_MEA_NUM_OF_MEASURE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55608 $SCS_MEA_RETRACTION_FEED` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55610 $SCS_MEA_FEED_TYP` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55623 $SCS_MEA_EMPIRIC_VALUE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55625 $SCS_MEA_AVERAGE_VALUE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55630 $SCS_MEA_FEED_RAPID_IN_PERCENT` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55631 $SCS_MEA_FEED_PLANE_VALUE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55632 $SCS_MEA_FEED_FEEDAX_VALUE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55633 $SCS_MEA_FEED_FAST_MEASURE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55761 $SCS_J_MEA_SET_NUM_OF_ATTEMPTS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55762 $SCS_J_MEA_SET_RETRAC_MODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55763 $SCS_J_MEA_SET_FEED_MODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55770 $SCS_J_MEA_SET_COUPL_SP_COORD` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD 55771 $SCS_J_MEA_SET_CAL_MODE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD42940 $SC_TOOL_LENGTH_CONST` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD42942 $SC_TOOL_LENGTH_CONST_T` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD42950 $SC_TOOL_LENGTH_TYPE` | 2 | note, parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54611` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54615 $SNS_MEA_CAL_EDGE_BASE_AX1` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54616 $SNS_MEA_CAL_EDGE_UPPER_AX1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54617 $SNS_MEA_CAL_EDGE_PLUS_DIR_AX1` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54618 $SNS_MEA_CAL_EDGE_MINUS_DIR_AX1` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54619 $SNS_MEA_CAL_EDGE_BASE_AX2` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54620 $SNS_MEA_CAL_EDGE_UPPER_AX2` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54621 $SNS_MEA_CAL_EDGE_PLUS_DIR_AX2` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54622 $SNS_MEA_CAL_EDGE_MINUS_DIR_AX2` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54625 $SNS_MEA_TP_TRIG_MINUS_DIR_AX1` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54626 $SNS_MEA_TP_TRIG_PLUS_DIR_AX1` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54627 $SNS_MEA_TP_TRIG_MINUS_DIR_AX2` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54628 $SNS_MEA_TP_TRIG_PLUS_DIR_AX2` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54629 $SNS_MEA_TP_TRIG_MINUS_DIR_AX3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54630 $SNS_MEA_TP_TRIG_PLUS_DIR_AX3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54631 $SNS_MEA_TP_EDGE_DISK_SIZE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54632 $SNS_MEA_TP_AX_DIR_AUTO_CAL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54633 $SNS_MEA_TP_TYPE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54634 $SNS_MEA_TP_CAL_MEASURE_DEPTH` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD54760 $SNS_MEA_FUNCTION_MASK_PIECE` | 3 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD55618 $SCS_MEA_SIM_ENABLE` | 1 | parameter_controls | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SD55630 $SCS_MEA_FEED_MEASURE` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `SETMS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_CALNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_CORA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_CPA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_CPO` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_DLNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_EVNUM` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_FA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_ID` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_INCA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_K` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_KNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_KNUM1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_MA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_MCBIT` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_MD` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_MFS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_MVAR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_NMSP` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_PRNUM` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_SETV` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_STA1` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_SZA` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_SZO` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TDIF` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TLL` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TMV` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TNAME` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TNVL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TSA` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TUL` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_TZL` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `S_VMS` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `TRACYL` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `TRANSMIT` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[10]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[11]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[13]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[20]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[4]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[6]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[7]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[8]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVI[9]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR _OVI` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[0]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[12]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[20]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[27]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[28]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[29]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[30]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[31]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `_OVR[8]` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `calibration tool` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `calibration tool lathe` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `calibration tool wear` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `empirical value EVN` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `fixed probe` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `mean value` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `mean value Mv` | 2 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycle` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles` | 21 | is_a, limit, note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles calibration` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles driven tool probe` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles supplementary parameters` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles turning X axis` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles turning multi-spindle` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles turning plane` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring cycles turning spindle` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `measuring system` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `milling measuring planes` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `mirroring` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `mono probe` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `probe` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `probe calibration` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `probe correction angle` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `probe tool type` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `star probe` | 5 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool length assignment G17` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool length assignment G18` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool length assignment G19` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool measurement` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool probe` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool probe calibration` | 4 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool probe trigger setting data` | 1 | limit | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool type 710` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `tool type 713` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `turning measuring plane` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `weighting factor k` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `work offset correction coarse` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `work offset correction fine` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement` | 3 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_EVNUM` | 2 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_MVAR` | 2 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_NMSP` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_PRNUM` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_TDIF` | 1 | word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_TZL` | 2 | unit_of, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement S_VMS` | 2 | unit_of, word_meaning | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement permitted probe types milling` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece measurement permitted probe types turning` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 7 $TC_DP2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 7 $TC_DP21` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 7 $TC_DP22` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 7 $TC_DP3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 7 $TC_DP6` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 7 wear` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 8 $TC_DP2` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 8 $TC_DP21` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 8 $TC_DP22` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 8 $TC_DP3` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 8 $TC_DP6` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe SL 8 wear` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe turning` | 1 | is_a | measuring cycles manual (probing cycle programs), measuring-cycle source |
| sinumerik-840d | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | `workpiece probe turning lengths` | 1 | note | measuring cycles manual (probing cycle programs), measuring-cycle source |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `G30` | 1 | note | post-processor writing advice, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `M6` | 1 | same_block | post-processor writing advice, not control behaviour |
| tormach-pathpilot | Tormach Knowledge Base: PathPilot Post Processor Guidelines | `program syntax` | 2 | note | post-processor writing advice, not control behaviour |

## c. Unverified

Every fact with `verified` other than `yes` was dropped, as in batches 1-11. This includes the value `fixed` (a fact that the checker corrected).

## d. Private data

All new text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, library names and ids, and long hashes. One note named a home-directory path of the control; it was put into words.

Source ids are replaced by the public title and part number. Sources of the new lines:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| fanuc-0if-mc | `B-64694EN-2/01` | FANUC Series 0i-MODEL F Plus For Machining Center System Operator's Manual, B-64694EN-2/01 |  | first part |
| fanuc-0if-mc | `B-64694EN-2/01-part2` | FANUC Series 0i-MODEL F Plus For Machining Center System Operator's Manual, B-64694EN-2/01 |  | second part |
| fanuc-30i-mc | `B-64490EN/03` | FANUC Series 30i/31i/32i-MODEL B Parameter Manual, B-64490EN/03 |  |  |
| sinumerik-808d-mill | `808D-ADV-ISO-dialects-12-2018` | SINUMERIK 808D ADVANCED Programming and Operating Manual (ISO Turning/Milling) | 12/2018 | milling facts |
| sinumerik-808d-turn | `808D-ADV-ISO-dialects-12-2018-turning` | SINUMERIK 808D ADVANCED Programming and Operating Manual (ISO Turning/Milling) | 12/2018 | turning facts |
| sinumerik-828d-mill | `828D-NC-Programming-07-2024` | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | 07/2024 | first part |
| sinumerik-828d-mill | `828D-NC-Programming-07-2024-part2` | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | 07/2024 | second part |
| sinumerik-828d-mill | `828D-NC-Programming-07-2024-part3` | SINUMERIK 828D NC programming, Programming Manual, A5E48764001B AH | 07/2024 | third part |
| sinumerik-840d | `6FC5397-7BP40-3BA2-07-2021` | SINUMERIK ISO dialects Function Manual, 6FC5397-7BP40-3BA2 | 07/2021 |  |
| sinumerik-840d | `840Dsl-Cycles-Externally-03-2009` | SINUMERIK 840D sl G code programming: Programming cycles externally, Programming Manual | 03/2009 |  |
| sinumerik-840d | `A5E44904897B-AA-12-2018` | SINUMERIK 840D sl Measuring cycles, Programming Manual, A5E44904897B AA | 12/2018 |  |
| sinumerik-840d | `DMG-Trainings-Akademie-840D-Tabellen-NHX5000` | (not exported) |  |  |
| sinumerik-840d | `ISO-Turning-Programming-Manual-2022-07` | SINUMERIK ONE ISO Turning Programming Manual, A5E52211627B AA | 07/2022 |  |
| sinumerik-840d | `U23672A` | ROMI DCM 620 5X CNC Siemens 840D Programming and Operation Manual, U23672A |  | a machine builder's manual |
| tormach-pathpilot | `KB-Post-Processor-Guidelines` | Tormach Knowledge Base: PathPilot Post Processor Guidelines |  |  |
| tormach-pathpilot | `UM10564-0826A` | Tormach UM10564 24R Operator's Manual | 0826A |  |
| tormach-pathpilot | `UM10770-1223A` | Tormach UM10770 PathPilot User Guide for Plasma | 1223A |  |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Alarm and message lists go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot). For the others they are held and listed by key and page for the owner to decide.

## f. Sources with no public title

462 facts held.

## g. Cited pages with no text

None.

## h. Other controls of CamCraftLabs#539

Batches 12-15 hold each control of the issue whose data changes. For the other controls no file changes: each fact that is not in `data/` was dropped for the clean room, held as a bulk alarm or message list, or decided by an earlier export. The exception is `estlcam`: its facts are new, and the issue gives the decision to export it to the owner. It has no file, and a test pins its count at 0.

## Reproduce

The export scripts read the private knowledge graph and the user's own document library, so they are not in this repository. `cargo test -p ncfacts` checks the committed data (schema, key rules, sort order, duplicates, pinned counts, and the guards of `crates/ncfacts/tests/data_batch_15.rs`).
