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

- top: a vise with plain jaws on parallels (two parallel faces (0 and 5), nothing past the jaws; the part spans 40.0 mm along the jaws, inside a 101.6 mm vise; watch: the milling force presses the part down and out; short parts can lift in the jaws); or step jaws in the vise (the part is 30.0 mm tall and spans 40.0 mm along the jaws: short enough for step jaws; watch: step jaws come in pairs and raise the part; check the tool clears them)

## Findings

2 findings, the most serious first.

1. **costly** `MACH-HOLE-DEEP`: Deep hole: D4.00 hole, 24.0 mm deep
   - Faces: face 6
   - Fix: Make the hole shorter or larger in diameter.
2. **note** `MACH-HOLE-FLAT-BOTTOM`: Blind hole with a flat bottom: D4.00 hole, 24.0 mm deep
   - Faces: face 6
   - Fix: Allow a drill-point (cone) bottom on the drawing.
