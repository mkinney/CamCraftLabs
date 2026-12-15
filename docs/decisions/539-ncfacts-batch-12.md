## CamCraftLabs#539 - ncfacts export of the later knowledge-graph batches, batch 12

**Decided.** Export 15 controls again in full from the current graph: two new ones (`agie-agievision`, `flow-flowcut`) and 13 others. Seven of the others get new lines (`fagor-8055m`, `fagor-8055t`, `fanuc-macro-b`, `haas-ngc-mill`, `mitsubishi-m800`, `sinumerik-802d-turn`, `syntec-mill`); `grbl`, `grblhal`, `heidenhain-tnc640`, `linuxcnc`, `mach4` and `tinyg` export the same lines as before. The rules are the ones of batches 1-11. Counts per control and per reason are in [`docs/ncfacts-audit/batch-12.md`](../ncfacts-audit/batch-12.md).

**Carried lines.** A fact that the graph holds unchanged keeps its committed line. This keeps the rewordings and the drops of every earlier review without a second decision. Exporting every fact again from the raw text was considered and not chosen: it would undo hand fixes.

**Restated rule claims stay.** The lines that #539 lists as "no longer in the graph" for `grbl`, `grblhal`, `linuxcnc`, `mach4`, `tinyg`, `heidenhain-tnc640` and `haas-ngc-mill` never came from the graph. They restate hand-written nc-lint rules (#8, #125), so they stay.

**Unverified.** As before, only `verified` = `yes` is exported. Facts that the checker corrected (`fixed`) stay out. Changing this is an owner decision, because batches 1-11 dropped them too.

**Clean room.** Dropped by subject: the Mitsubishi M800 touch-probe and workpiece installation-error settings, and the Haas probe variables of the pilot rule. Dropped: one AGIE fact about post-processor output, and the AGIE centring and alignment actions (below). Kept as control behaviour: Mitsubishi automatic tool length measurement (TLM) and skip settings, including `#8711` and `#8712`, SINUMERIK 802D drilling and boring cycles, FANUC macro executor call rules.

**Mitsubishi `#8711` and `#8712` stay.** The fourth review asked whether `#8711` (TLM L meas axis) is part of the automatic TLM that this decision keeps with `#8004` to `#8006`. The Alarm/Parameter Manual (M800/M80 edition page 215, M800V/M80V edition page 227) says `#8711` sets the axis used by the tool length measurement function, and `#8712` is its pair. The Instruction Manual (R 2025-01, page 334) says the TLM screen uses the axis chosen in `#8711` and `#8712`. So both are settings of the same TLM function, not touch-probe settings of the workpiece installation cycle (`#8701` to `#8706`, still dropped). Dropping them with the cycle was considered and not chosen. A one-line setting that names an axis is control behaviour, as `#8004` to `#8006` are. The earlier drop of the two lines (third review) is undone.

**A bare number is not always an alarm number.** The bulk-list hold covers alarm and message lists. The AGIE input-format guide numbers its actions (`8031`), and the FANUC Macro Executor manual numbers its parameters (`9010`). The first run of this batch held both as alarm numbers because the subject is a bare number. They are exported now: 53 AGIE action facts and 28 FANUC parameter facts. Holding them until the owner decides the database-right question was considered and not chosen: they are neither alarms nor messages.

**AGIE centring and alignment actions.** Dropped by the clean room, as for the Charmilles cycles of batch 1 ([`2-ncfacts-batch-1.md`](2-ncfacts-batch-1.md)): the multi-touch actions 8040, 8043, 8045, 8046, 8048, 8051 and 8083, and 8052 (offset of the two AGIEPILOT guides), 30 facts. 8043 ("Centring of a nose", page 123) was found at the second review. The page lists the parameters of a centring action (wire tension, bath, precision, start point, displacement, rotation, distances) in the family of 8040 (hole) and 8045 (2 faces). It does not state the number of touches. A nose is the corner of two faces, so the action is taken as multi-touch: this is a judgement call, as for 8052. Treating 8052 as a plain action was considered and not chosen: it is taken as a guide measurement, which is a judgement call. The single-contact touch and edge actions 8042, 8044 and 8047 stay, as single-contact edge finding did in batches 1 and 7.

**Sources.** The two Fagor 8040/55 cycle summaries print no publisher, edition or part number. They are cited by their printed title and carry a note.

**Rule sets.** `agie-agievision` has no rule set yet. It exported no facts when wave 9 (#445) skipped it. Rule sets for new controls are separate issues.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts.
