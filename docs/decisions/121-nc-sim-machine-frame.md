---
issue: 121
summary: "nc-sim collision in machine coordinates: `[geometry] frame = \"machine\"` (G53, Z at the spindle nose), the job's `--work-offset` and `--tool-envelope`, every axis of the path placed by what it is measured from and \"not simulated\" where that is not known; the solids that a file has are checked and their hits reported though others are missing; the 770MX table placed from UM10587 and TD10627 (`calibration`, to be measured); the cycle time holds feed moves to the per-axis feed limits"
---

## CamCraftLabs#121 - nc-sim collision in machine coordinates, with the job's work offset and tool

**Decided.**

1. **A frame for the solids.** `[geometry] frame` in a machine file is `"program"` (the
   default, as before: every work offset is zero) or `"machine"`: the X, Y and Z of G53, with
   Z at the spindle nose.
2. **Three values of the job.** `nc-sim <program>` takes `--work-offset X,Y,Z` (the machine
   position of the program's zero, with tool lengths measured from the spindle nose),
   `--tool-envelope DIAMETER,LENGTH[,HOLDER_DIAMETER,HOLDER_LENGTH]` and
   `--start-position X,Y,Z` (the machine position of the spindle when the program starts),
   all in the machine file's units. The envelope goes before the machine file's
   `[collision]`.
3. **Each axis of each end point knows what it is measured from.** Work coordinates get the
   offset. G53 gets none, and its Z is the nose, so the tip is one tool length lower. The
   same holds for Z in work coordinates without G43. G43 is taken to hold the envelope's
   length.
4. **What is not known is not placed.** The program start without `--start-position`, the
   stored G28/G30 positions, the place where a tool change or a probing move ends, a second work offset, and a canned
   cycle that starts in other coordinates are "not simulated", each reason once with its
   first line. When the end point of such a move is known, that point is still checked. When
   the whole move is known to stay above every solid, it needs no reason.
5. **A missing solid no longer stops the check.** The solids that the file has are checked
   and hits are reported. The status stays `not_simulated`, with what is missing, until all
   four solids are there and the whole path was placed. In machine coordinates that needs
   `--start-position` and a program with no tool change, G28/G30, probing move, second work
   offset, cutter compensation (point 7) or other item of point 4. **A program with an M6 never gets "checked: no
   collision"**, also on a fully measured machine: no fact gives the motion of the change or
   where it ends. Its hits are still reported. The JSON `collision` object gains `frame`,
   `work_offset`, `start_position` and `checked_against` (empty when no point was checked).
6. **The 770MX gets its table**, `basis = "calibration"`: derived from documents, not
   measured. Table 26 x 8 in and spindle to table at most 13.75 in: UM10587 0626A p. 33. The
   axes, and the machine origin at the ends of travel: the same manual pp. 106 and 156. Table
   centre at machine X7 Y-3.75: ATC owner's guide TD10627 1220A p. 3. That is X -6 to 20,
   Y -7.75 to 0.25, top at Z -13.75. Under the top, down to one Z travel lower, everything
   inside the outline counts as table; the real thickness is not in the documents.
7. **Cutter compensation is never clear**, in both frames. G41/G42 hold the tool beside the
   programmed path by an offset that no fact gives (the value behind D). Each move with it on
   is "not simulated", and so is each move after G40 until a block gives the axes of the
   plane again, because the tool is still beside the path. The programmed path is still
   checked and its hits are reported.

In the same PR, the cycle time holds a feed move to the `[feed] x`, `y`, `z` limit of each
axis. Lines take it in the estimate and in the lower bound. An arc takes it in the estimate
as if the axis had the full speed all the way; the lower bound uses only the normal axis of
a helix, because the axes of the plane are at full speed only for a moment.

**Why.** The path of nc-sim has every work offset at zero, and the solids had to be in that
same frame. No measured table, column or enclosure has a fixed place there: it moves with
each job's work offset. So even correct 770MX measurements would have been checked in the
wrong place. A wrong place is worse than no check, because a program that hits the table
could pass. Machine coordinates are the frame in which an owner can measure a machine once,
and in which Tormach's guide gives the table centre.

Keeping back hits because the enclosure is missing helped nobody: a tool that meets the table
does so with or without an enclosure. A clear result is a different claim, so it still needs
everything. The per-axis feed limits were in the machine file since CamCraftLabs#99 and gave
findings, but the cycle time did not use them: a 770MX plunge at F300 was timed at 300 in/min
on an axis that feeds at most 250.

**Dropped.**
- Taking a missing work offset as zero: the table would be 13.75 in under the program's zero,
  and almost every program would be "clear".
- The column as a plane 8.6 in behind the spindle (UM10587 0626A p. 33): its width and its
  span in Z are not in the documents, so any box would be a guess. The same for the head and
  the enclosure (the enclosure kit guide TD10712 1119A gives no dimensions on pp. 1 to 12).
- The table's `basis` as `manual`: the numbers are printed, their place is our derivation.
- The lower of the two clearances (12.75 in on the specification sheet of 07/21) or the two
  mixed: the current manual and the sheet of 03/26 both give 13.75 in. The source names the
  other one and the owner measures it. Until then a path within 1 in above the table may be
  closer than the check says.
- Work offsets and tools of a lane run: the programs of the lane have no setup on file.
- The motion of M6 itself: no fact gives it. A machine-file value for the change position
  could place the move after it, but not the way there, so it would not make a clear result.
- Moving the path by the radius of the tool envelope for G41/G42: the D value can be a wear
  offset near zero or a full radius, and the program does not say which. Dropping the hits on
  the programmed path of such moves: a cut deep into the table would then be silent.
- Taking the program start as machine zero or as the first point: where the operator left the
  spindle is a fact of the job, and the first move can hit the table.

**Cost to change.** Machine files without `frame` and callers of `collision::check` and
`report::json` work as before. A measured value replaces a derived one in the machine file
with no code change; `tests/collision_setup.rs` pins the present box to its source. Renaming
`frame`, the three options or the JSON fields breaks their callers. A setup with several work
offsets or a tool table needs a job file, which is a new format.
