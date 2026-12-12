# Tormach 770MX: machine values from the operator manuals (CamCraftLabs#173)

The values that `machines/tormach-770mx.toml` needs, read from Tormach's own manuals.
Each value is written in our own words with the document, its version and the printed page.
"Not in manual" means that the pages named below do not give a number; the owner's runs or
another source must give it. "Not checked" means that nobody has looked for the value in that
manual yet: it is open, not absent. The machine file takes these values (CamCraftLabs#99,
[decisions/99-770mx-machine-values.md](decisions/99-770mx-machine-values.md)); where the
two manuals differ it took the stricter value until the owner named the serial prefix: the
shop's machine starts with **MF** (owner, 2026-12-11, CamCraftLabs#173), so the file now
has the MF column and declares `serial_prefix = "MF"`
([decisions/174-mf-serial-prefix.md](decisions/174-mf-serial-prefix.md)).

## Which manual

Tormach has two operator manuals for the 770MX. The serial number plate says which one applies:

- **MF manual:** *UM10587: 770MX Operator's Manual*, Version 0626A (Tormach, 2026). For
  machines whose serial number starts with **MF** (page 3 says so).
- **ML manual:** *UM10864: 770MX Operator's Manual*, Version 1225B (Tormach, 2025). For
  machines whose serial number starts with **ML**.

The two manuals give different feed limits, spindle minimum and spindle power. The owner
said (2026-12-11, CamCraftLabs#173): the shop's 770MX serial starts with **MF**, so the
machine file takes the MF column of UM10587 0626A.

Page numbers are the printed page numbers in the page footer.

## Values

| Machine file key | MF manual (UM10587, 0626A) | ML manual (UM10864, 1225B) | Machine file now |
|---|---|---|---|
| `travel.x` (length of travel) | 14 in, p. 33 (also p. 106) | 14 in, p. 30 (also p. 98) | 14.0 (was 28.0, twice the travel) |
| `travel.y` | 7.5 in, p. 33 (also p. 106) | 7.5 in, p. 30 (also p. 98) | 7.5 (was 15.0) |
| `travel.z` | 13.25 in, p. 33 (also p. 106) | 13.25 in, p. 30 (also p. 98) | 13.25 (was 26.5) |
| `spindle.min_rpm` | 175 rpm (lowest speed of the low belt range), p. 32 and p. 106 | 250 rpm, p. 98 | 175.0 (MF column; was 250.0, the stricter of two, until the owner named MF) |
| `spindle.max_rpm` | 10,000 rpm, p. 33 (high belt range up to 10,000, p. 32) | 10,000 rpm, p. 30 and p. 98 | 10000.0 |
| `feed.max_per_min`, `feed.x`, `feed.y`, `feed.z` | X and Y 300 in/min, Z 250 in/min, p. 32 and p. 33 | X and Y 450 in/min, Z 420 in/min, p. 30 | path 300.0; X 300.0, Y 300.0, Z 250.0 (MF column; was one number, 300.0, then the stricter of two) |
| `changer.pockets` | not in manual (the ATC section, pp. 60 to 67, gives no count) | not checked | 10 |
| `cycles.peck_clearance`, G73 | rise of 0.010 in after each peck, p. 223 | not checked | 0.01 |
| `cycles.peck_clearance`, G83 | not in manual (p. 225 says only that the rapid down stops a little above the last depth) | not checked | 0.01 |

### Other values the brief asked for

| Value | MF manual (UM10587, 0626A) | ML manual (UM10864, 1225B) |
|---|---|---|
| Spindle speed ranges | two belt ranges: low 175 to 3,250 rpm, high 525 to 10,000 rpm, p. 32 and p. 106 | one range, 250 to 10,000 rpm, p. 98 |
| Rapid (G0) rate | not in manual (p. 210 says only that G0 moves at the traverse rate, or slower if the machine cannot go that fast) | not checked |
| Feed rate override | slider, 1 to 200 percent; scales G1, G2 and G3 feeds, has no effect on G0 rapids, p. 158 | not checked |
| Maxvel override | slider that limits the maximum velocity; affects G0 and G1, p. 160 | not checked |
| Axis acceleration | not in manual (not on the specification pages 32, 33 or 106) | not in manual (not on pages 30 or 98) |
| Tool change time | not in manual | not checked |
| Tool change method | `M6` loads the tool with the ATC, or pauses for a manual change, as set on the Settings tab, p. 140 | not checked |
| Spindle taper | BT30, p. 33 and p. 106 | BT30, p. 30 and p. 98 |
| Spindle power | 1.5 hp (1.1 kW), p. 33 | 2 hp (1.5 kW), 4.5 hp peak, p. 30 |
| Spindle-to-table maximum clearance | 13.75 in, p. 33 | 13.75 in, p. 30 (minimum 0.5 in, same page) |

Tormach's 770MX specification sheets of 07/21 (p. 1) and 03/26 (p. 1) give the same
feed limits as the MF manual (X and Y 300, Z 250 in/min). Neither sheet gives a rapid rate,
axis acceleration, tool change time or spindle start time (03/26: pp. 1 and 2 read).

### Tool changer pockets: a different Tormach document

The MF operator manual gives no pocket count. Tormach's ATC owner's guide does:
*TD10627: Owner's Guide: 770MX Automatic Tool Changer (ATC)*, Version 1220A (Tormach, 2020),
page 2: the ATC tray holds up to 10 tools; a tool that is not in the tray gets a manual
tool change. This agrees with the machine file (10). It is not the operator manual, but
the owner accepts it as the source (CamCraftLabs#173, 2026-12-11): the order lists a
10-pocket ATC for the 770MX (BT30), which agrees.

## Geometry for the collision check (CamCraftLabs#121)

These are the sizes the manuals give for nc-sim's `[geometry.*]` solids and `[collision]`
envelope (see [nc-sim.md](nc-sim.md), "Machine geometry and collision"). They were read on
the specification pages of both manuals and in the system reference of the MF manual.

| Value | MF manual (UM10587, 0626A) | ML manual (UM10864, 1225B) |
|---|---|---|
| Table size | 26 x 8 in, p. 33 and p. 106 | 26 x 8 in, p. 30 |
| T-slots | three, 5/8 in, along X, p. 106 (spacing 2-3/8 in) | three, 5/8 in, p. 30 (spacing 2 in) |
| Spindle-to-table maximum clearance | 13.75 in, p. 33 | 13.75 in, p. 30 |
| Spindle-to-table minimum clearance | not on p. 33 | 0.5 in, p. 30 |
| Spindle centreline to machine column | 8.6 in, p. 33 | 8.6 in, p. 30 |
| What carries each axis | X along the long side of the table, Y along its short side, Z along the column (p. 106, section 5.1.3 and Figure 5-1): the table carries X and Y, the head carries Z | not checked |
| BT30 holder in the spindle | a gap of 2 mm between the holder flange and the spindle nose (p. 106) | not checked |
| Machine coordinate origin | the reference position, which each axis finds at the end of its travel (p. 156 and p. 174) | not checked |
| Head size, column width and height, enclosure walls | not in manual (not on the pages above) | not in manual (not on p. 30) |

The operator manuals give sizes, not places. One more Tormach document places the table: the
ATC owner's guide TD10627 (Version 1220A, p. 3) centres the table under the spindle at
machine position X7 Y-3.75. That is the middle of the travel (14 and 7.5 in), so machine X
runs from 0 up and machine Y from 0 down.

**The table in the machine file** is derived from these documents, in machine coordinates
(`[geometry] frame = "machine"`, the coordinates of G53, Z at the spindle nose):

| Bound | Value | From |
|---|---|---|
| X | -6 to 20 in | centre X7 (TD10627 p. 3), length 26 in (UM10587 p. 33) |
| Y | -7.75 to 0.25 in | centre Y-3.75 (TD10627 p. 3), width 8 in (UM10587 p. 33) |
| Z, top | -13.75 in | largest spindle-to-table clearance (UM10587 p. 33), with Z0 at the top of the travel (pp. 106 and 156) |
| Z, bottom | -27 in | our own choice: one Z travel under the top. The thickness is not in the documents |

**A conflict in the clearance.** The 770MX specification sheet of 07/21 gives 12.75 in (p. 1);
the one of 03/26 (p. 1) and both operator manuals give 13.75 in. The larger one also fits the
ML manual's own numbers: 0.5 in smallest clearance plus 13.25 in of Z travel (p. 30). If this machine has 12.75 in,
its table is 1 in higher than the file says, and the check would miss a hit in that inch.

**A drawing that agrees, for the other serials.** Tormach's space planning drawing 54362
(*770MX Mill Space Planning*, revision A, 2025-12; sheet 5 prints 50445 as its number) has
more sizes. The copy that was read is
named for **ML** machines, and this machine is MF, so the machine file takes nothing from it.
It says that its numbers can differ by 12 mm and that nobody may scale it. It gives:

| Value | Drawing 54362 | Sheet |
|---|---|---|
| Table outline from its centre | 13.0 in to each side in X, 4.0 in in Y | 5 |
| Travel from the table centre | 7.0 in to each side in X, 3.8 in in Y: the travel is centred on the table, as TD10627 p. 3 says | 5 |
| Parts beside the table outline | to 21.9 in from the centre at one end in X, and to 6.5 in on one side in Y; the box in the machine file does not have them | 5 |
| Tool holder above the table top at the Z limits | 13.65 in and 0.40 in. With the 2 mm gap under the nose (UM10587 p. 106) the first one fits a clearance of 13.75 in, not 12.75 in | 5 |
| Spindle axis to the enclosure sides | 79.9 cm and 61.6 cm | 4 |
| Table to the enclosure at the X limits | 5.2 cm and 8.4 cm left free | 4 |
| Column width and height, head size | no number | 1 to 5 |

On this machine the head, column and enclosure move with the spindle relative to the table
(p. 106). The machine file would give them `moves_with = "spindle"` (head) or `"spindle_xy"`
(column, enclosure); see
[decisions/121-nc-sim-collision-carriers.md](decisions/121-nc-sim-collision-carriers.md).

What the owner must measure (each value goes into `machines/tormach-770mx.toml` with
`basis = "calibration"` and the measurement as `source`, in machine coordinates):

1. **Table, to confirm the derived box** (`moves_with = "table"`): the machine position with
   the spindle axis over two opposite corners of the table top (expected X-6 Y-7.75 and
   X20 Y0.25; they are outside the travel, so measure from the ends of travel with a rule),
   and the distance from the spindle nose to the table top with the head at `G53 Z0`
   (expected 13.75 in, or 12.75 in).
2. **Column** (`moves_with = "spindle_xy"`): its face is 8.6 in from the spindle axis
   (manual), on the +Y side (Figure 5-1, p. 106). Needed: its width in X from the spindle
   axis, and its Z span in machine coordinates.
3. **Head** (`moves_with = "spindle"`): its box around the spindle axis, from the spindle
   nose up.
4. **Enclosure** (`moves_with = "spindle_xy"`): the walls that the table can reach, from
   the spindle axis. The enclosure kit's installation guide TD10712 (Version 1119A,
   pp. 1 to 12) gives no dimensions. Expected from the ML drawing above: 79.9 cm and 61.6 cm
   from the spindle axis to the sides.
5. **Tool envelope**: the tool and holder of the job, given with `--tool-envelope`. Count the
   2 mm gap between the flange and the nose (p. 106) in the holder length.
6. **Which manual**: answered — the serial prefix is MF (owner, 2026-12-11,
   CamCraftLabs#173), and the file takes the MF column. The minimum clearance of
   0.5 in is in the ML manual only, so it is not a check on this machine's table Z.

## What this meant for the machine file (done in CamCraftLabs#99)

- The old travel values were twice the manual travel in both manuals, as the file's
  WARNING note suspected. The file now has 14 x 7.5 x 13.25 in.
- Both manuals give a lower Z feed limit than X and Y. The machine file format now takes a
  limit per axis (`[feed] x`, `y`, `z`), and the file has the stricter column (MF).
- The spindle minimum in the file is now the MF column (175 rpm): the owner named the
  prefix MF on 2026-12-11 (CamCraftLabs#173), and the file declares `serial_prefix = "MF"`.
- The G83 gap, a rapid rate and an acceleration were not found on the pages read (the ML
  manual's rapid rate and G83 gap are not checked yet). These stay for the owner's runs (run
  sheet programs 08 and 09 measure the peck gaps).

## How this was read

The pages were read in the PDFs in the owner's library, not by a full-text search; a value
on a page not named above may have been missed. The manual text and PDFs are not in this
repository. An older MF edition (Version 1223A, 2023-12) is also in the library; its values
were not compared.
