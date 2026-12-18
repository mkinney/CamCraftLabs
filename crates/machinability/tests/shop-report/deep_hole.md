# Machinability report: deep_hole.brep.json

Score 90 of 100 (easy): 2 problems in 2 places.

## Settings

| Setting | Value |
|---|---|
| Material | aluminum-6061 |
| Smallest tool radius | 3.00 mm |
| Coolant | Flood |
| Setups | 1 setup: top |

## Findings

2 findings, the most serious first.

1. **costly** `MACH-HOLE-DEEP`: Deep hole: D4.00 hole, 24.0 mm deep
   - Faces: face 6
   - Fix: Make the hole shorter or larger in diameter.
2. **note** `MACH-HOLE-FLAT-BOTTOM`: Blind hole with a flat bottom: D4.00 hole, 24.0 mm deep
   - Faces: face 6
   - Fix: Allow a drill-point (cone) bottom on the drawing.
