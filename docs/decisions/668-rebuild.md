---
issue: 668
summary: "gcode-sim level 2: a 2.5D part rebuilt as features from the tool paths, checked against the simulation, written as a SolidCraft command script"
---

## CamCraftLabs#668 - gcode-sim --rebuild: an editable SolidCraft model from a program (level 2)

**Decided.** `gcode-sim --rebuild` writes the cut part as a SolidCraft command script (`<name>.solidcraft.json`): the stock box, one cut for each flat floor, one bore or drilled hole for each round plunge. The report gets an optional `rebuild` object; without the option the report is as before.

- *Regions from the simulation, curves from the paths.* The flat and bull-nose tools run alone on a second dexel stock. Each level where columns end is a set of regions. Each edge point of a region is placed on the exact boundary of the tool's swept area, and the line or circle that makes the boundary there is the curve of the outline. The grid only finds the regions, so the sizes do not depend on `--res`.
- *Every cut starts at the stock top.* A deeper floor is cut from the top through the floors above it. That gives the same solid as the simulation's columns, and a feature can be changed or deleted on its own.
- *Holes are separate.* Drills and cones that go straight down do not take part in the floors, so a hole in a pocket does not break the pocket's outline.
- *Curves within 0.4 of `--tol` become one.* The programs round to 4 places of an inch, and an arc's lead-in is a few micrometres off its line. Without this, one side of a pad is three lines.
- *The result is checked.* The features are cut into a new stock and compared with the full simulation. At a wall, a column may have any height that the nine cells there have. What differs is listed with its tool and its lines, and the exit status is 1.

**Can be wrong without notice.** The check is as coarse as the grid: a rib or a gap thinner than about two cells can be missed, so use a fine `--res` for small details. The check compares the features, not SolidCraft's solid; only the CI lane compares that, for its three programs.

**Why a script and not a `.sc` file.** SolidCraft's own command line writes the design from the script, so gcode-sim does not need SolidCraft's file format or a new dependency.

**Sources.** The commands and their parameters are as SolidCraft 0.58.0's public documentation and parameter schemas give them (MIT OR Apache-2.0). No text or code of it was copied. The test programs are CamCraft's posted Labs test part and programs written by hand for this issue.

**Dropped.**
- Fitting lines and arcs to the grid's cells: the sizes would be off by part of a cell.
- Reading intent from the operation comments of a post: it works for one post only.
- Chamfers and corner radii as SolidCraft features: they are reported as not rebuilt.

**Cost to change.** All of it is in `crates/gcode-sim/src/rebuild/`; only `script.rs` knows SolidCraft.
