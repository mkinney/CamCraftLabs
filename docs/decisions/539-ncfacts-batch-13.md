## CamCraftLabs#539 - ncfacts export of the later knowledge-graph batches, batch 13

**Decided.** Export 15 controls: 14 new ones and `prototrak`, whose facts grew. The rules are the ones of batches 1-11. Counts per control and per reason are in [`docs/ncfacts-audit/batch-13.md`](../ncfacts-audit/batch-13.md).

**Carried lines.** As in batch 12, a fact that the graph holds unchanged keeps its committed line.

**Unverified.** As before, only `verified` = `yes` is exported.

**Clean room.** Dropped by subject: the Anilam 6000i spindle probe and tool probe canned cycles with their parameters, the ProtoTRAK RMX part probing events and measure routines, and the Mazak Matrix settings of workpiece measurement. Kept as control behaviour: the plain probe move and probe-select codes, automatic tool length measurement codes, tool presetter settings, manual tool calibration, and the interfaces of a machine builder's tapping and bar-feeder sub-programs. A sub-program that only taps or feeds bar is not a measuring cycle, and no macro code is exported. Dropping them as well was considered and not chosen.

**Sources.** Some manuals are in French; the facts are in English and the source keeps the French title. A scanned manual carries a note that it was read by OCR.

**Rule sets.** The new controls have no rule set yet. Rule sets for new controls are separate issues.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts.
