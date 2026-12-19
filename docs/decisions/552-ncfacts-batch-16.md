---
issue: 552
summary: "ncfacts export of knowledge-graph batches 27-35 in batches 16-18 under the rules of batches 1-15: 23 new controls (one of them has no verified fact and exports nothing), then the changed ones; bare-number subjects that are parameters are exported, alarm lists stay held"
---

## CamCraftLabs#552 - ncfacts export of knowledge-graph batches 27-35, batch 16

**Decided.** Export 12 new controls. The rules are the ones of batches 1-15. Counts per control and per reason are in [`docs/ncfacts-audit/batch-16.md`](../ncfacts-audit/batch-16.md). The rest of CamCraftLabs#552 follows in batch 17 (the other new controls) and batch 18 (the controls that changed).

**Unverified.** As before, only `verified` = `yes` is exported. A fact that the checker corrected (`fixed`) stays out.

**Clean room.** Nothing was dropped: no source of this batch has a measuring-cycle chapter. Kept as control behaviour: the measuring instructions of the Siemens NC language (`MEAS`, `MEAW`), the touch probe on/off codes `M73` and `M74` of the Doosan lathe, and the manual tool setting with a dial comparator on the EMCOTRONIC M1.

**Alarm lists.** The bulk rule holds a subject that is a bare number, because most of them are alarm numbers. Five EMCO WinNC 840D subjects are machine or setting data with a bare number (`20240`, `36100`, `36110`, `43410` on the mill, `43300` on the lathe). They are parameters, so they are exported. All other bare numbers stay held.

**Sources.** Some manuals have no part number; the source then has the printed title only. The Adtech manual is in Chinese and the EMCOTRONIC M1 manual is in French; the facts are in English. The source title of the Daewoo manual leaves out the name of its author.

**Rule sets.** The new controls have no nc-lint rule set yet. Rule sets for new controls are separate issues.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts.
