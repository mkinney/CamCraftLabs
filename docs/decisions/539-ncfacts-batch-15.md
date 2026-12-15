## CamCraftLabs#539 - ncfacts export of the later knowledge-graph batches, batch 15

**Decided.** Export again 7 controls that the export had before: `fanuc-0if-mc`, `fanuc-30i-mc`, `sinumerik-808d-mill`, `sinumerik-808d-turn`, `sinumerik-828d-mill`, `sinumerik-840d` and `tormach-pathpilot`. The rules are the ones of batches 1-11. Counts per control and per reason are in [`docs/ncfacts-audit/batch-15.md`](../ncfacts-audit/batch-15.md). This is the last batch.

**Carried lines.** As in batch 12, a fact that the graph holds unchanged keeps its committed line.

**Unverified.** As before, only `verified` = `yes` is exported. Most of the unverified drops of `fanuc-0if-mc` stay out for this reason.

**Clean room.** The SINUMERIK 840D sl measuring cycles manual is dropped whole. In the SINUMERIK 828D manual the built-in measuring cycles and the parameters and setting data of measuring are dropped by subject. Skip and probe G-codes, the measuring instructions of the NC language, automatic tool length measurement and probe M codes stay. In the Tormach post-processor guidelines only the new writing advice is dropped. The PathPilot behaviour facts of that document stay, as in the earlier export.

**Sources.** The earlier export held the facts of two Tormach manuals because it had no public title for them. Both manuals print a title, a number and a version, so their facts are exported now. The DMG training tables stay held.

**Other controls.** The other controls of #539 get no change: their remaining facts were dropped or held by an earlier export. `estlcam` is not exported. The issue gives that decision to the owner, and a question on the issue asks for it.

**Lint rules.** Two effects on the generated rule sets:
- The 808D manual of the ISO dialect numbers its modal groups differently from the native language. The specs of `sinumerik-808d-mill` and `sinumerik-808d-turn` cover the native language only, so the new spec field `skip_qualifiers` keeps the `ISO dialect` facts out. Their rule files do not change. A filter for every spec was dropped: the `sinumerik-840d` set cites ISO dialect facts on purpose.
- The `sinumerik-828d-mill` set is regenerated. The G function table of its programming manual (pages 1194-1196) adds codes to modal groups 10, 13 and 15, so the lint now refuses two codes of these groups in one block, for example G95 with G96.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts.
