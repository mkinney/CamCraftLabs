---
issue: 663
summary: "nc-lint, the post checker, cl-check and nc-sim: what was not checked is a result of its own, listed by line, with exit status 3; travel limits end where the program leaves the work offset of the job; cl-check readers refuse each code that is not on their list; nc-sim finds before G20 or G21 only what is over a limit in both units"
---

## CamCraftLabs#663 - Not checked is a result of its own

**Decided.** The four checkers use the same exit statuses: 0 clean, 1 an error or a finding, 2 usage or input error, 3 no error but something was not checked. Status 1 goes before 3. Each part that was not checked is listed with its line and its reason.

- **nc-lint.** A macro statement, an address given twice, a word that no rule reads, line ends of CR alone and a program with no block are listed. The G and M codes of a macro statement still count for the modal state; a code with an expression leaves the state unknown, and no rule fires on an unknown state. A rule file with no rule and a run with no program are refused (2).
- **Post checker.** The travel limits belong to the first work offset that the program selects. After another offset, G52, G92, a G10 that is not a tool entry, parameter input (G10 L50, L52, L70), or a write to an offset parameter, each move is listed and no limit is applied. The program is back in the coordinates of the job when it selects the first offset again and nothing has written or shifted it. G52 with zero ends its own shift (FANUC America Setup p. 161, Haas Mill Programming p. 52, LinuxCNC p. 891).
- **cl-check.** The three program readers have a list of the codes and the letters they follow and refuse every other by its line. The moves before that line are checked and their findings count (status 1); nothing after it is. A dwell is not a move. A change of the work offset is refused, because the check knows the place of one only. The readers do not know the control, so a code that means something harmless on one control is read only when it changes no path on any control in `data/ncfacts`: M10, M11, M88 and G187 P1 to P3, and on a lathe M41, M42 and M89. On a mill those three stay refused: M41 and M42 are mirror image on GSK 218M, M89 is a modal cycle call on Heidenhain.
- **nc-sim.** No fact gives the units at program start. Before G20 or G21 a feed or a travel is a finding only when it is over the limit in inch and in mm; the rest is listed as not checked. The travel counts the reach of an arc. Status 1 also for a finding that stops the program on this machine (travel, collision).

**Why.** Someone reads a result with no finding as a checked program. A block that a checker passes over, or reads with another meaning than the control, must therefore never give that result.

**Dropped.** A `--strict` option: the plain command would still say clean. Status 1 for both: a lane could then not tell a fault from a macro program, and the probing programs of CamCraft would fail each night. Offsets in the limits file of the post checker, so that the limits hold in every offset: more input to get wrong, and G92 depends on where the machine stands; it can come later without a change of the statuses. An assumed power-on unit for nc-sim: no fact for it.

**Cost to change.** The statuses are read by the nightly lanes, the rs274 comparison of the post checker and whoever calls the tools; a new meaning needs a change in each. The nightly lanes accept 3 with a notice and fail on 1 and 2.
