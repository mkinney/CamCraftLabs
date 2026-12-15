# ncfacts export of the later knowledge-graph batches, batch 17: audit

Audit of batch 17 (CamCraftLabs#552), 11 controls: `doosan-dnm5700-828d`, `fanuc-0id-lathe`, `fanuc-0id-mc`, `fanuc-0m`, `fidia-classe-c`, `makino-mgw`, `mazak-eia-iso-640m`, `mazak-mazatrol-m32`, `romi-siemens-840d-mc`, `selca-s4000`, `takamaz-x10i-21itb`. The rules are the ones of batches 1-15, with the fixes of their reviews ([`docs/ncfacts-audit.md`](../ncfacts-audit.md), [`batch-15.md`](batch-15.md)). Page texts were read locally for the audit only; no page text, PDF or document-library file is in this repository. Held facts and earlier lines that left `data/` are in [`batch-17-held.md`](batch-17-held.md).

## Summary

| control | extracted | verified=yes | exported | of which unchanged | of which new | of which restated rule claims | dropped: unverified | dropped: clean room | held: bulk list | held: no public source | held: no page text | dropped: duplicate | dropped at an earlier review |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| doosan-dnm5700-828d | 57 | 0 | 0 | 0 | 0 | 0 | 57 | 0 | 0 | 0 | 0 | 0 | 0 |
| fanuc-0id-lathe | 2762 | 2087 | 2027 | 0 | 2027 | 0 | 675 | 0 | 56 | 0 | 0 | 4 | 0 |
| fanuc-0id-mc | 2435 | 1926 | 1864 | 0 | 1864 | 0 | 509 | 0 | 48 | 0 | 0 | 14 | 0 |
| fanuc-0m | 669 | 530 | 445 | 0 | 445 | 0 | 139 | 0 | 85 | 0 | 0 | 0 | 0 |
| fidia-classe-c | 1682 | 1309 | 929 | 0 | 929 | 0 | 373 | 367 | 12 | 0 | 0 | 1 | 0 |
| makino-mgw | 1998 | 1549 | 1279 | 0 | 1279 | 0 | 449 | 218 | 52 | 0 | 0 | 0 | 0 |
| mazak-eia-iso-640m | 2485 | 2098 | 2025 | 0 | 2025 | 0 | 387 | 0 | 72 | 0 | 0 | 1 | 0 |
| mazak-mazatrol-m32 | 437 | 195 | 194 | 0 | 194 | 0 | 242 | 0 | 1 | 0 | 0 | 0 | 0 |
| romi-siemens-840d-mc | 759 | 608 | 599 | 0 | 599 | 0 | 151 | 0 | 9 | 0 | 0 | 0 | 0 |
| selca-s4000 | 3408 | 2883 | 2395 | 0 | 2395 | 0 | 525 | 76 | 255 | 157 | 0 | 0 | 0 |
| takamaz-x10i-21itb | 198 | 189 | 188 | 0 | 188 | 0 | 9 | 1 | 0 | 0 | 0 | 0 | 0 |
| **total** | **16890** | **13374** | **11945** | **0** | **11945** | **0** | **3516** | **662** | **590** | **157** | **0** | **20** | **0** |

Each control was exported again in full. A fact that the knowledge graph holds unchanged since its last export keeps its committed line (*unchanged*), so the rewordings and drops of the earlier reviews stay. All other facts went through sections a to g as *new*. *Restated rule claims* are lines that were written from the hand-written nc-lint rules (CamCraftLabs#8 and #125), not from the graph; they stay.

## a. Wording (no copied text)

A run of **8 or more consecutive words** of `note` or `object` that also occurs on the cited page (PDF: the page and its neighbours; web sources: the whole document) flags a new fact. Flagged fields, and fields that named an alarm number, were rewritten in our own words.

| control | flagged facts | note flagged | object flagged | note reworded | object reworded | note dropped |
|---|---|---|---|---|---|---|
| doosan-dnm5700-828d | 0 | 0 | 0 | 0 | 0 | 0 |
| fanuc-0id-lathe | 71 | 53 | 21 | 53 | 21 | 0 |
| fanuc-0id-mc | 39 | 28 | 13 | 28 | 13 | 0 |
| fanuc-0m | 13 | 13 | 1 | 13 | 1 | 0 |
| fidia-classe-c | 3 | 2 | 1 | 2 | 1 | 0 |
| makino-mgw | 34 | 23 | 11 | 23 | 11 | 0 |
| mazak-eia-iso-640m | 65 | 46 | 25 | 46 | 25 | 0 |
| mazak-mazatrol-m32 | 5 | 4 | 1 | 4 | 1 | 0 |
| romi-siemens-840d-mc | 2 | 2 | 0 | 2 | 0 | 0 |
| selca-s4000 | 40 | 26 | 14 | 26 | 14 | 0 |
| takamaz-x10i-21itb | 13 | 9 | 12 | 9 | 12 | 0 |

Most flagged fields named an alarm number, were argument lists or stayed close to the manual. Alarm numbers were removed and the behaviour kept; lists became a count with the first and last word.

Re-check of the 11945 new lines: **0** fields with an 8-word run left.

## b. Clean room

Rule (AGENTS.md): nothing from Autodesk/HSMWorks/Fusion sources or other CAM post processors, no probing-macro code and no measuring-cycle sources. A probing or measuring cycle is dropped by subject. The controls' own probe and skip G-codes are control behaviour and stay.

Dropped: in the Fidia manual the chapters of the probe and laser measuring cycles (pages 243 to 283), with the same codes in its overview tables, the tool measurement cycle `M27` and the automatic workpiece alignment; in the Makino manual the touch-sensing positioning and measuring cycles `G75` to `G87` with their parameters and result variables; in the Selca manuals the measuring cycles `G872` and `G873` with their result parameters, and the probe digitizing cycles `G877` to `G891`; on the Takamaz lathe the M code that ends a measuring macro. Kept as control behaviour: `G31`, automatic tool length measurement (`G36`, `G37`) with its parameters, macro call parameters, the ROMI probing on/off codes, and the Fidia axis-assignment codes and scaling notes for copy machining with a probe, which are not measuring cycles.

New drops of this export:

| control | source | subject | facts | predicates | reason |
|---|---|---|---|---|---|
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `ANGLE` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `AUTOAL.DAT` | 2 | note | automatic workpiece alignment with a probe, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `CIRCLE` | 1 | is_a | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `CQA` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `CUTTERS` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `D` | 2 | modal, word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DIAMETER` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DX` | 2 | modal | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DX-1` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DX1` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DY` | 2 | modal | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DY-1` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DY1` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DZ` | 2 | modal | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DZ-1` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `DZ1` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `E` | 1 | modal | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `FIDIA reference tool` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `FSC` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G172` | 10 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G173` | 8 | is_a, modal, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G177` | 14 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179` | 6 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179 D` | 1 | word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179 E` | 1 | word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179 H` | 2 | limit, word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179 X` | 1 | word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179 Y` | 1 | word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G179 Z` | 1 | word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G59` | 2 | is_a, note | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G73` | 25 | is_a, modal, note, requires_word, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G73 E` | 2 | limit, word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G73 L` | 2 | limit, word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G73 R` | 1 | word_meaning | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G74` | 18 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G74 D` | 1 | note | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G75` | 14 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G76` | 13 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G77` | 13 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G78` | 19 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G79` | 12 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G80` | 2 | is_a | built-in measuring cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `G80` | 10 | cancels, is_a, modal, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `GET CORNER` | 2 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `GET HOLE` | 4 | is_a, note, takes_word | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `GET POINT` | 1 | is_a | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `H` | 3 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `L` | 1 | modal | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `LENCUT` | 2 | note, word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `LENGTH` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `M06` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `M19` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `M27` | 3 | is_a, takes_word | tool measurement cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `M27 T..` | 1 | note | tool measurement cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `M27 T00` | 2 | is_a, note | tool measurement cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MAX.SP.` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MQAMIS` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MQAPAR AXISTIME` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MQAPAR DEFL` | 2 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MQAPAR FEEDCONTACT` | 2 | note, parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MQRPAR FEED` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `MQRPAR RADIUS` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `PLPROT` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `PRESETD` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `PRESETL` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `PROBE SETUP` | 3 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `R` | 2 | modal, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `RADIUS` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `REGDEFL` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `REGDFCC` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `REGDXYZ` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `REGRTCP` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `RESCQA` | 2 | cancels, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `ROTDEFL` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `ROTO_TMS` | 2 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `SIPP` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `SLOWDIST` | 2 | note, parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `STYRAD` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `SWDGT` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `SWDGT DM` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `SWDGT ER` | 1 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `SWPROBE` | 2 | parameter_controls | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMMPAR ABSLENGTH` | 2 | is_a, note | tool measurement cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMS` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMS laser` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSARMTIM` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSCYST` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSERRMAX` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSLEAVB` | 2 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSPAR DELTAS` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSPAR ENABLE` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSR100` | 1 | is_a | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSSLDST` | 4 | note, word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSSPDTIM` | 2 | limit, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSTOOLU` | 2 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TMSTUZSEC` | 2 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TOLCUT` | 2 | note, word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TOLDIAM` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TOLLENG` | 1 | word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TOLSHAPE` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `TYPE` | 4 | limit, note, word_meaning | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `XC YC ZC` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `XE YE ZE` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `XR YR ZR` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `automatic workpiece alignment` | 7 | note | automatic workpiece alignment with a probe, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 227` | 3 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 228` | 3 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 229` | 3 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 230` | 7 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 231` | 5 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 232` | 3 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 233` | 4 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 236` | 4 | is_a, note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `cycle 246` | 3 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `external measurement software` | 2 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `interactive measurement cycles` | 1 | is_a | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `laser M-functions` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `laser-measurement` | 7 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `measurement cycle` | 5 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `measurement cycle config files` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `measurement spindle speed` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `preset spindle speed` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `tolerance-table` | 3 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `tool TYPE 100` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `tool TYPE 99` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `tool measurement comparison` | 4 | note | tool measurement cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `tool measurement cycle` | 1 | note | tool measurement cycle, dropped as a whole |
| fidia-classe-c | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | `tool-table` | 1 | note | chapter of the probe and laser measuring cycles, dropped whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#520` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#521` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#522` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#523` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#525` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#526` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#527` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#528` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#550` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#551` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#552` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#553` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#554` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#555` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#556` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#557` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#558` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `#559` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75` | 4 | in_modal_group, note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 I` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 J` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 K` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 R` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 X` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 Y` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75 Z` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G75-G85` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G76` | 26 | is_a, limit, modal, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G76-G85` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G77` | 10 | is_a, limit, modal, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G78` | 8 | note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G79` | 10 | note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G80` | 9 | note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G81` | 14 | note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G82` | 16 | note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G82 W` | 4 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G83` | 15 | is_a, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G84` | 11 | is_a, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G84 A` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G84 R` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G85` | 10 | is_a, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G85 A` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G85 R` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G86` | 17 | is_a, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G86 A` | 1 | word_meaning | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G86 L` | 1 | unit_of | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `G87` | 18 | is_a, note, takes_word | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM 672` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM 673` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM200` | 2 | note, parameter_controls | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM203` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM205` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM206` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM207` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `PRM603` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `parameter 200` | 1 | note | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `parameter 570` | 1 | parameter_controls | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `parameter 706` | 1 | parameter_controls | touch-sensing positioning and measuring cycle, dropped as a whole |
| makino-mgw | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) | `parameter 7557` | 1 | parameter_controls | touch-sensing positioning and measuring cycle, dropped as a whole |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `G872` | 11 | is_a, note, takes_word | built-in measuring cycle, dropped as a whole |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `G873` | 3 | is_a, note | built-in measuring cycle, dropped as a whole |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `P90` | 1 | note | result parameter of the measuring cycles G872 and G873 |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `P90-P99` | 1 | note | result parameter of the measuring cycles G872 and G873 |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `P91` | 1 | note | result parameter of the measuring cycles G872 and G873 |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `P92` | 1 | note | result parameter of the measuring cycles G872 and G873 |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `P98` | 1 | note | result parameter of the measuring cycles G872 and G873 |
| selca-s4000 | Selca S4045-S4045P User and Programming Manual, CMA44506097E | `P99` | 1 | note | result parameter of the measuring cycles G872 and G873 |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G872` | 7 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G873` | 7 | is_a, modal, note, takes_word | built-in measuring cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G877` | 1 | takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G879` | 3 | takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G880` | 1 | note | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G881` | 5 | modal, takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G882` | 1 | note | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G883` | 6 | modal, takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G884` | 10 | takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G888` | 4 | takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G889` | 6 | takes_word | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G890` | 1 | is_a | probe digitizing cycle, dropped as a whole |
| selca-s4000 | Selca CNC S4000/S3000 Programming Functions | `G891` | 4 | is_a, takes_word | probe digitizing cycle, dropped as a whole |
| takamaz-x10i-21itb | Takamaz X-10i CNC Precision Lathe Instruction Manual | `M96` | 1 | is_a | M code that ends a measuring macro |

## c. Unverified

Every fact with `verified` other than `yes` was dropped, as in batches 1-15. This includes the value `fixed` (a fact that the checker corrected). `doosan-dnm5700-828d` has 57 facts and all of them are `fixed`, so it exports nothing and gets no data file; a test pins it at 0.

## d. Private data

All new text fields were scanned for local paths, hostnames, URLs, e-mail addresses, personal names, library names and ids, and long hashes.

Source ids are replaced by the public title and part number. Sources of the new lines:

| control | extraction doc id | `source` in data | `edition` | note |
|---|---|---|---|---|
| fanuc-0id-lathe | `B-64304EN-1/02` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Operator's Manual (For Lathe System), B-64304EN-1/02 | 2010-08 |  |
| fanuc-0id-lathe | `B-64310CM-01-rest-T` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Parameter Manual, B-64310CM/01 |  | Chinese-language manual, second part, lathe facts |
| fanuc-0id-lathe | `B-64310CM-01-rest2-T` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Parameter Manual, B-64310CM/01 |  | Chinese-language manual, third part, lathe facts |
| fanuc-0id-mc | `B-64304CM-2/01` | FANUC Series 0i-MODEL D/0i Mate-MODEL D User's Manual (Machining Center System), B-64304CM-2/01 |  | Chinese-language manual, title translated |
| fanuc-0id-mc | `B-64310CM-01-rest` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Parameter Manual, B-64310CM/01 |  | Chinese-language manual, second part |
| fanuc-0id-mc | `B-64310CM-01-rest2` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Parameter Manual, B-64310CM/01 |  | Chinese-language manual, third part |
| fanuc-0id-mc | `B-64310CM/01` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Parameter Manual, B-64310CM/01 |  | Chinese-language manual |
| fanuc-0id-mc | `B-64310EN-02-pp1-100` | FANUC Series 0i-MODEL D/0i Mate-MODEL D Parameter Manual, B-64310EN/02 |  | pages 1 to 100 |
| fanuc-0m | `FANUC-O-series-zh` | FANUC O Series operating and programming manual (reference material) |  | Chinese-language manual, title translated, no part number printed |
| fidia-classe-c | `MDO1271-V2R9` | Fidia Classe M / Classe C user and programming manual V2R9, MDO1271 | 4, 12/2001 | Portuguese-language manual, title translated |
| makino-mgw | `10WC6-NF01-0007E` | Makino Wire Electrical Discharge Machine Programming Instruction Manual, 10WC6-NF01-0007(E) |  |  |
| mazak-eia-iso-640m | `H735PB0013E` | Mazak MAZATROL FUSION 640M Programming Manual EIA/ISO, H735PB0013E |  |  |
| mazak-mazatrol-m32 | `Mazatrol-M32-Parameters` | Mazak MAZATROL M32 PARAMETERS |  | no part number printed |
| romi-siemens-840d-mc | `Romi-U23672` | ROMI DCM 620 5X CNC Siemens 840D Programming and Operation Manual, U23672 |  | a machine builder's manual; Hungarian-language edition |
| selca-s4000 | `CMA44506097E` | Selca S4045-S4045P User and Programming Manual, CMA44506097E | 8, September 2006 |  |
| selca-s4000 | `Selca-Dispensa-2009` | (not exported) |  | course handout with no title page |
| selca-s4000 | `Selca-S3000-S4000-GM-0702` | Selca CNC S4000/S3000 Programming Functions | 07.02 | no part number printed |
| takamaz-x10i-21itb | `Takamaz-X10i-21iTB-appendix` | Takamaz X-10i CNC Precision Lathe Instruction Manual |  | appendix; no part number printed |

`extractor` is the model name; `extracted_at` is the date of the checked extraction file.

## e. Bulk alarm/message lists

Alarm and message lists go into `data/` only for open-doc controls (LinuxCNC, the Grbl family, Tormach PathPilot). For the others they are held and listed by key and page for the owner to decide.

## f. Sources with no public title

157 facts held. They are the facts of a Selca course handout that has no title page and no part number.

## g. Cited pages with no text

None.

## Reproduce

The export scripts read the private knowledge graph and the user's own document library, so they are not in this repository. `cargo test -p ncfacts` checks the committed data (schema, key rules, sort order, duplicates, pinned counts, and the guards of `crates/ncfacts/tests/data_batch_17.rs`).
