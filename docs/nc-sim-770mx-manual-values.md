# Tormach 770MX: machine values from the operator manuals (CamCraftLabs#173)

The values that `machines/tormach-770mx.toml` needs, read from Tormach's own manuals.
Each value is written in our own words with the document, its version and the printed page.
"Not in manual" means that the pages named below do not give a number; the owner's runs or
another source must give it. "Not checked" means that nobody has looked for the value in that
manual yet: it is open, not absent. This file does not change the machine file: CamCraftLabs#174
does that after the first runs.

## Which manual

Tormach has two operator manuals for the 770MX. The serial number plate says which one applies:

- **MF manual:** *UM10587: 770MX Operator's Manual*, Version 0626A (Tormach, 2026). For
  machines whose serial number starts with **MF** (page 3 says so).
- **ML manual:** *UM10864: 770MX Operator's Manual*, Version 1225B (Tormach, 2025). For
  machines whose serial number starts with **ML**.

The two manuals give different feed limits, spindle minimum and spindle power. **The owner
must say which serial prefix the shop's 770MX has** before CamCraftLabs#174 picks a column.

Page numbers are the printed page numbers in the page footer.

## Values

| Machine file key | MF manual (UM10587, 0626A) | ML manual (UM10864, 1225B) | Machine file now |
|---|---|---|---|
| `travel.x` (length of travel) | 14 in, p. 33 (also p. 106) | 14 in, p. 30 (also p. 98) | 28.0 (wrong: twice the travel) |
| `travel.y` | 7.5 in, p. 33 (also p. 106) | 7.5 in, p. 30 (also p. 98) | 15.0 (wrong: twice the travel) |
| `travel.z` | 13.25 in, p. 33 (also p. 106) | 13.25 in, p. 30 (also p. 98) | 26.5 (wrong: twice the travel) |
| `spindle.min_rpm` | 175 rpm (lowest speed of the low belt range), p. 32 and p. 106 | 250 rpm, p. 98 | 175.0 |
| `spindle.max_rpm` | 10,000 rpm, p. 33 (high belt range up to 10,000, p. 32) | 10,000 rpm, p. 30 and p. 98 | 10000.0 |
| `feed.max_per_min` | X and Y 300 in/min, Z 250 in/min, p. 32 and p. 33 | X and Y 450 in/min, Z 420 in/min, p. 30 | 300.0 (one number for all axes) |
| `changer.pockets` | not in manual (the ATC section, pp. 60 to 67, gives no count) | not checked | 10 |
| `cycles.peck_clearance`, G73 | rise of 0.010 in after each peck, p. 223 | not checked | 0.01 |
| `cycles.peck_clearance`, G83 | not in manual (p. 225 says only that the rapid down stops a little above the last depth) | not checked | 0.01 |

### Other values the brief asked for

| Value | MF manual (UM10587, 0626A) | ML manual (UM10864, 1225B) |
|---|---|---|
| Spindle speed ranges | two belt ranges: low 175 to 3,250 rpm, high 525 to 10,000 rpm, p. 32 and p. 106 | one range, 250 to 10,000 rpm, p. 98 |
| Rapid (G0) rate | not in manual (p. 210 says only that G0 moves at the traverse rate, or slower if the machine cannot go that fast) | not checked |
| Axis acceleration | not in manual (not on the specification pages 32, 33 or 106) | not in manual (not on pages 30 or 98) |
| Tool change time | not in manual | not checked |
| Tool change method | `M6` loads the tool with the ATC, or pauses for a manual change, as set on the Settings tab, p. 140 | not checked |
| Spindle taper | BT30, p. 33 and p. 106 | BT30, p. 30 and p. 98 |
| Spindle power | 1.5 hp (1.1 kW), p. 33 | 2 hp (1.5 kW), 4.5 hp peak, p. 30 |
| Spindle-to-table maximum clearance | 13.75 in, p. 33 | 13.75 in, p. 30 (minimum 0.5 in, same page) |

### Tool changer pockets: a different Tormach document

The MF operator manual gives no pocket count. Tormach's ATC owner's guide does:
*TD10627: Owner's Guide: 770MX Automatic Tool Changer (ATC)*, Version 1220A (Tormach, 2020),
page 2: the ATC tray holds up to 10 tools; a tool that is not in the tray gets a manual
tool change. This agrees with the machine file (10). It is not the operator manual, so the
owner decides whether it counts as the source.

## What this means for the machine file (for CamCraftLabs#174)

- The travel values in the machine file are twice the manual travel in both manuals, as the
  file's WARNING note suspected. The manual values are 14 x 7.5 x 13.25 in.
- The machine file has one feed limit for all axes. Both manuals give a lower Z limit than
  X and Y. A single number that is safe for every axis is the Z limit; a per-axis limit
  needs a change to the machine file format. That choice belongs to CamCraftLabs#174.
- The spindle minimum (175) and the feed limit (300) in the file match the MF manual, not
  the ML manual.
- The G83 gap, a rapid rate and an acceleration were not found on the pages read (the ML
  manual's rapid rate and G83 gap are not checked yet). These stay for the owner's runs (run
  sheet programs 08 and 09 measure the peck gaps).

## How this was read

The pages were read in the PDFs in the owner's library, not by a full-text search; a value
on a page not named above may have been missed. The manual text and PDFs are not in this
repository. An older MF edition (Version 1223A, 2023-12) is also in the library; its values
were not compared.
