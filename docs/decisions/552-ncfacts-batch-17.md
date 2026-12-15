## CamCraftLabs#552 - ncfacts export of knowledge-graph batches 27-35, batch 17

**Decided.** Export 10 new controls. An eleventh, `doosan-dnm5700-828d`, exports nothing. The rules are the ones of batches 1-15. Counts per control and per reason are in [`docs/ncfacts-audit/batch-17.md`](../ncfacts-audit/batch-17.md).

**Unverified.** As before, only `verified` = `yes` is exported. All 57 facts of `doosan-dnm5700-828d` are corrected ones (`fixed`), so the control has no data file and a test pins it at 0. To include corrected facts is a decision of the owner.

**Clean room.** Dropped whole:

- Fidia: the chapters of the probe and laser measuring cycles (pages 243 to 283), the same codes in the overview tables, the tool measurement cycle `M27`, and the automatic workpiece alignment with a probe.
- Makino: the touch-sensing positioning and measuring cycles `G75` to `G87` with their parameters and result variables.
- Selca: the measuring cycles `G872` and `G873` with their result parameters, and the probe digitizing cycles `G877` to `G891`.
- Takamaz: `M96`, the end of a measuring macro.

Kept as control behaviour: `G31`, automatic tool length measurement (`G36`, `G37`) with its parameters, macro call parameters, and the ROMI probing on/off codes `M52` and `M53`. Two are judgement calls. The Fidia codes `M82` to `M89` and the scaling notes serve copy machining with a probe: they assign axes or size the probe pin and do not measure, so they stay. The Selca digitizing cycles move the probe themselves, so they go, like the digitizing cycles of earlier batches.

**Alarm lists.** Bare-number subjects that the FANUC 0i-D and 0-M manuals document as parameters are exported. The Selca `E` numbers are an error list, so they are held, although the bulk rule did not name that form.

**Sources.** The Selca course handout has no title page, so its 157 facts are held (audit section f). The Chinese, Portuguese and Hungarian manuals are named in the audit; the facts are in English.

**Rule sets.** The new controls have no nc-lint rule set yet. Rule sets for new controls are separate issues.

**Cost to change.** Each choice is one line in the private decision inputs. A new run rewrites the data files and the pinned counts.
