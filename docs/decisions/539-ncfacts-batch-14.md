## CamCraftLabs#539 - ncfacts export of the later knowledge-graph batches, batch 14

**Decided.** Export 7 controls: four new ones (`heidenhain-tnc310`, `heidenhain-tnc320`, `heidenhain-tnc406`, `heidenhain-tnc7-basic`) and `brother-speedio`, `mazak-mazatrol-t` and `okuma-osp-p300`, whose facts grew. The rules are the ones of batches 1-11. Counts per control and per reason are in [`docs/ncfacts-audit/batch-14.md`](../ncfacts-audit/batch-14.md). The batch has fewer than 15 controls because these are large.

**Carried lines.** As in batch 12, a fact that the graph holds unchanged keeps its committed line.

**Unverified.** As before, only `verified` = `yes` is exported.

**Clean room.** The TNC 320 and TNC7 basic manuals of measuring cycles are dropped whole, as the TNC 640 one was in batch 4. In the other sources, measuring is dropped by subject: the HEIDENHAIN touch-probe cycles with their input defaults, result Q parameters and probe machine parameters, the Brother automatic workpiece measurement with its result variables, the Mazak T-32 MES units and two Okuma probing subprogram calls. Kept as control behaviour: skip G-codes, probe on/off and measure-ON M codes, suppression of probe monitoring, system data reads and coordinate systems. Keeping the result parameters was considered and not chosen: batch 4 dropped them.

**Scope of the measuring drops (after the review of PR #544).** The Brother result variables include result set 1 (`#3601` to `#3608`), as the other three sets do. The MES units include their start and end M codes (`M-code 100` to `M-code 117`) and their parameters (`A6`, `U3`, `U21`, `U22`, as `U4` and `U59`): each names one dropped unit and is not a probe on/off or measure-ON code. Keeping these M codes as control behaviour was considered and not chosen. Kept, because the claim is about another subject: the Brother `G10` L98 and L99 and `G10 Q`, which write work offsets from stored results (coordinate systems); the Mazak END unit SHIFT restriction and the `G425 I` table of unit ID codes, which name the MES unit.

**Sources.** The TNC 406 manual is in Portuguese. One Mazak scan prints no publication number and is cited by its title. The Okuma OSP-300L guide is a machine dealer's guide and its source entry says so.

**Rule sets.** The new controls have no rule set yet. Rule sets for new controls are separate issues.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts. The 26 lines dropped after the review were removed from the data files by hand; the private inputs do not have these drops yet, and the tests of `data_batch_14.rs` fail on a run that brings them back.
