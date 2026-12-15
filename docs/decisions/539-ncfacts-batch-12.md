## CamCraftLabs#539 - ncfacts export of the later knowledge-graph batches, batch 12

**Decided.** Export 15 controls again in full from the current graph: two new ones (`agie-agievision`, `flow-flowcut`) and 13 whose facts changed or grew. The rules are the ones of batches 1-11. Counts per control and per reason are in [`docs/ncfacts-audit/batch-12.md`](../ncfacts-audit/batch-12.md).

**Carried lines.** A fact that the graph holds unchanged keeps its committed line. This keeps the rewordings and the drops of every earlier review without a second decision. Exporting every fact again from the raw text was considered and not chosen: it would undo hand fixes.

**Restated rule claims stay.** The lines that #539 lists as "no longer in the graph" for `grbl`, `grblhal`, `linuxcnc`, `mach4`, `tinyg`, `heidenhain-tnc640` and `haas-ngc-mill` never came from the graph. They restate hand-written nc-lint rules (#8, #125), so they stay.

**Unverified.** As before, only `verified` = `yes` is exported. Facts that the checker corrected (`fixed`) stay out. Changing this is an owner decision, because batches 1-11 dropped them too.

**Clean room.** Dropped by subject: the Mitsubishi M800 touch-probe and workpiece installation-error settings, and the Haas probe variables of the pilot rule. Dropped: one AGIE fact about post-processor output. Kept as control behaviour: Mitsubishi automatic tool length measurement and skip settings, SINUMERIK 802D drilling and boring cycles, FANUC macro executor call rules.

**Sources.** The two Fagor 8040/55 cycle summaries print no publisher, edition or part number. They are cited by their printed title and carry a note.

**Rule sets.** `agie-agievision` has no rule set yet. It exported no facts when wave 9 (#445) skipped it. Rule sets for new controls are separate issues.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts.
