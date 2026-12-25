# Machinability report: deep_hole.brep.json

Score 90 of 100 (easy): 2 problems in 2 places.

## Settings

| Setting | Value |
|---|---|
| Material | aluminum-6061 |
| Smallest tool radius | 3.00 mm |
| Coolant | Flood |
| Setups | 1 setup: top |

## How to hold

- top: a vise with plain jaws on parallels (two parallel faces (0 and 5) 40.0 mm apart that share 40.0 x 30.0 mm, nothing past the jaws; the part is 40.0 mm long in 101.6 mm jaws; watch: the milling force presses the part down and out: check that the vise opens this far, and that a short part does not lift)
- top: Good to know: Put the part in the middle of the jaws. If it must sit at one end, put a packing piece at the other end.

## Findings

2 findings, the most serious first.

1. **costly** `MACH-HOLE-DEEP`: Deep hole: D4.00 hole, 24.0 mm deep
   - Faces: face 6
   - Fix: Make the hole shorter or larger in diameter.
2. **note** `MACH-HOLE-FLAT-BOTTOM`: Blind hole with a flat bottom: D4.00 hole, 24.0 mm deep
   - Faces: face 6
   - Fix: Allow a drill-point (cone) bottom on the drawing.

## What the model does not say

- The model has sharp outside edges. Should they be broken, and by how much? Say so on the drawing, and name each edge that must stay sharp.
