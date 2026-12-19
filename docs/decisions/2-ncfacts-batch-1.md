---
issue: 2
summary: "ncfacts full export: 92 more controls in 7 batches, pilot audit rules, one decision file per batch"
---

## CamCraftLabs#2 - ncfacts full export, batch 1/7

**Decided.** Batch 1 exports 9017 verified facts for 13 of 14 controls (`adtech-hc`, `agie-agievision` (no fact exported, see Bulk lists), `bridgeport-dx32`, `brother-speedio`, `brother-tc-s2d`, `brother-tc225`, `buildbotics`, `carbide-motion`, `carvera`, `centroid-cnc12`, `charmilles-sinker`, `charmilles-wedm`, `cincinnati-a2100di`, `cincinnati-cl-laser`) to `data/ncfacts/<control>.jsonl`, with the pilot audit rules unchanged. Of 11403 extracted facts, 1265 were dropped as unverified, 458 dropped by the clean room, and 663 held out as bulk alarm/message lists. No source was held for a missing title and no cited page lacked text. The audit is in [`docs/ncfacts-audit/batch-1.md`](../ncfacts-audit/batch-1.md), the held facts by key and page in [`batch-1-held.md`](../ncfacts-audit/batch-1-held.md), and the counts are pinned in `crates/ncfacts/tests/data_batch_1.rs`.

**Why.** These are the same rules as the pilot (CamCraftLabs#2, [2-ncfacts-schema.md](2-ncfacts-schema.md)), so a later batch or a fold-in reviewer can check each batch the same way.

**Sources.** Every source is named by the title (and part number, where one is printed) from its title page, cover or page title, not the file or library name. Four ADTECH manuals, the Brother TC-215/225 manual and the Robofil 300/310/500/510 pocket guide have no part number printed; their facts are kept under the printed title alone. Three of the sources are scans; their titles were read from the cover. The Buildbotics G-code page is a web-UI help template from the open-hardware Buildbotics firmware sources and is named that way.

**Clean room.** No source in this batch is a probing-macro or measuring-cycle manual, or from Autodesk/HSMWorks, so no whole source was dropped. Dropped as whole subjects, with every predicate:
- the built-in automatic workpiece measuring cycles of the Brother SPEEDIO and TC-S2D manuals (G120-G129, G168, G10 L98/L99 and the measuring settings, and the `#3601-#3638` result variables): 306 facts;
- the Charmilles Robofil multi-touch centring, alignment and guide-measuring cycles and their command words (G71-G73, G78, G79, G940-G945 in the 2005 manual; CEN, MID, PAL, CAL, CRN, EXC, GME, MTOL and the matching dialog cycles, and the 1999 manual's alignment command words WAL, WPA, RAL and PART RETURN/RPA, which follow the alignment cycles they run; the 2005 `H` guide-distance address of G79): 106 facts. G70/G71 mean inch/mm in the 1999 manual, so the 2005 measuring codes were dropped fact by fact in that manual only;
- the Cincinnati CL laser edge-detection macro programs (G65 P9700-P9712 and their common variables #519-#531): 33 facts;
- Centroid M60 (a 5-axis digitizing macro) and M290 (probe digitizing) with its status variable `#25021`: 13 facts.

Kept as plain control behaviour: skip and probe moves (G31, G38.x, Brother G131/G132, Centroid M115/M116/M125/M126), single-contact edge finding (Charmilles G70 and EDG/EDP, the SP1-SP3 contact-sense commands), probe arm/disarm and tool-setter M-codes and parameters (Cincinnati M58/M59, Centroid touch-off parameters), and the Carvera G32 bed-levelling grid probe. G32 is kept because it compensates motion and does not measure the part. Single-contact versus multi-touch is a judgement call; the owner may want to drop the single-contact codes as well.

**Bulk lists.** Alarm and message facts are held out for every control in this batch. `agie-agievision` comes from a messages manual, so all 201 of its verified facts are held and none is exported. A first export kept 7 `note` facts whose subject is a message number; the review of PR #36 caught them, and the filter now checks the subject pattern as well as the predicate. `carbide-motion` runs Grbl firmware, but its sources are Carbide 3D's own guides, not the Grbl project's documents. It is therefore not in the open-doc set, and its 7 Grbl alarm facts are held with the others.

**Wording.** 99 facts had an 8-word run in common with the cited page: 60 notes and 41 objects were rewritten, and no note was dropped. Most were address-letter lists of canned cycles and macro keyword lists. They were rewritten as alphabetical sets, or as a count with a grouping, so the manual's order is lost (as in the pilot). Notes that repeated alarm text now name the alarm class instead. The re-check of the final export found 0 runs.

**Dropped.** We considered dropping every probe-related fact of the measuring chapters (also G31/G131 skip and the measurement-signal settings) and rejected it, because the brief keeps a control's own skip and probe codes. We also considered keeping the Brother and Charmilles measuring cycles as control behaviour and rejected that too, because the pilot dropped Sinumerik's built-in ShopMill/ShopTurn measuring dialogs in the same way.

**Cost to change.** The decisions are data in the export scripts' per-batch inputs (titles, clean-room subjects, rewrites). Changing one of them means a re-export of this batch: the JSONL files, the audit doc and the pinned counts in `data_batch_1.rs` change together. Adding the held bulk lists later is a separate data PR per control.
