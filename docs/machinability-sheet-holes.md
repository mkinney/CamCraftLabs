# MACH-SHEET-HOLE: sheet-metal holes, tabs and corners (CamCraftLabs#641)

How the rule of [machinability](machinability.md#rules) measures, what it does not check, and its test parts. Decision: [decisions/641-sheet-holes.md](decisions/641-sheet-holes.md).

MACH-SHEET-HOLE reads the flat legs next to each bend: the outline of the leg's skin, what borders each piece of it (a cut edge, a bend, something else), and the round holes that go through. Holes on one axis in two flanges are two holes. A bend with no inside radius (CamCraftLabs#642) has no tangent line, so its legs are read only where they also meet a bend with a radius.

- **Distance to a bend.** The limit 1.5 t + R counts from the inside face of the bent leg, as the rule text of CamCraftLabs#641 says. For a 90 degree bend that face is R past the bend's tangent line, so the hole's edge must be 1.5 t from the tangent line. The issue's proposal also says "to the bend's tangent line", which would ask for R more; its example (1.5 mm sheet, R1.5, a D4 hole 2 mm from the tangent line: costly, needs 3.75) is a finding either way. For a shallower bend the two inside skins meet closer to the tangent line, at R x tan(angle / 2), and that is used; above 90 degrees R is used.
- **A laser or waterjet** has no punch, so the hole-size and corner limits matter less there. There is no setting for it yet; the corner note says so.
- **Not checked:** slots and windows as holes (their size, and the web between two of them unless it is a narrow parallel web), a flat leg with no bend next to it (the leg of a closed hem), and holes that are not square to the sheet.

The test parts `sheet_holes_ok` (every distance at its limit), `sheet_holes_bad` (each problem once) and `sheet_holes_channel` (two flanges with the same holes, relief windows) are written by `tools/step-reader/make_parts_plain7.py` (`python3 -I tools/step-reader/make_parts_plain7.py data/machinability/parts`). They are not in `expected.json`, which needs a SolidCraft script for each part; `crates/machinability/tests/sheet_holes.rs` checks them, from the STEP files too in the CI lane.
