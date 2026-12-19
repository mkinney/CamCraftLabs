---
issue: 121
summary: "nc-sim collision carriers: each solid says what it moves with (`table`, the default and the old behaviour; `spindle`; `spindle_xy`), so the head, column and enclosure of a bed mill whose table carries X and Y (the 770MX, manual p. 106) are placed right; spindle-carried solids are checked against the table-side solids, and a machine file whose spindle-carried solid always overlaps the tool envelope is refused"
---

## CamCraftLabs#121 - nc-sim collision: what each machine solid moves with

**Decided.** Each `[geometry.*]` solid in a machine file may say what it moves with:

- `moves_with = "table"` (the default, and the behaviour of
  [121-nc-sim-collision.md](121-nc-sim-collision.md)): the box is fixed in the program
  frame.
- `moves_with = "spindle"`: the box is fixed to the spindle in X, Y and Z. X and Y are
  measured from the spindle axis, Z from the spindle nose, which the check takes as the
  top of the `[collision]` envelope (tool tip + `length` + `holder_length`).
- `moves_with = "spindle_xy"`: the box is fixed to the spindle in X and Y only. X and Y
  are measured from the spindle axis; Z is a program-frame position.

At each sample, the tool and holder cylinders are checked against the `table` solids, as
before. Each solid that moves with the spindle is placed for that sample and checked
against the `table` solids too. A hit is the same `NS-COLLISION` finding, for example
"the head meets the table", with both sources. A spindle-carried solid keeps the same
place to the tool all the time, so that pair is checked once, when the machine file is
read. The loader refuses a `spindle` solid that overlaps the tool or holder cylinder,
and a `spindle_xy` solid whose footprint comes nearer to the spindle axis than the
larger of the tool and holder radii. Either one would be a wrong file, not a program
fault. The JSON `collision.solids[]` gains `moves_with`.

**Why.** The first collision step (CamCraftLabs#176) put every box in the program frame.
That is right for a solid that rides on the table. It is wrong for the 770MX, the first
machine. Its table carries X and Y, and the Z axis runs along the column: UM10587
770MX Operator's Manual (Version 0626A), p. 106, section 5.1.3 and Figure 5-1. So
relative to the part, the column and the base-mounted enclosure move with the spindle
in X and Y, and the head moves with it in all three axes. A fixed box for the head
would give a false hit where the tool tip enters the space the head once took. A fixed
column box would be in the wrong place for every program. With the old model, no
sourced 770MX column, head or enclosure could be written down correctly, and the check
would stay "not simulated" on that machine for good. On such a machine the real hazards
are table-side solids meeting spindle-side ones: the head landing on the table beside
the part, or the table running into the column. The new pairs cover those.

**Dropped.**
- Checking the tool against spindle-carried solids at each sample: their relation never
  changes, so the check is done once at load.
- Checking spindle-carried solids against each other: they move together, so no
  program can change it.
- A full kinematic chain (saddle, knee, moving column, gantry): three carriers cover the
  fixed-column bed mill and keep the old behaviour for the rest. A machine that needs
  more is an engine change.
- Workholding and stock as table-side solids: these change with each job. They need a
  job file, not a machine file.

**Cost to change.** The default keeps the old machine files and tests as they were. A new
carrier is an engine change. Renaming `moves_with` or its values breaks machine files and
JSON callers.

**Open for the owner (unchanged by this file).** The 770MX boxes and the tool envelope
are still not in `machines/tormach-770mx.toml`. The manual gives sizes but not their
places in the program frame; see
[../nc-sim-770mx-manual-values.md](../nc-sim-770mx-manual-values.md), "Geometry for the
collision check".
