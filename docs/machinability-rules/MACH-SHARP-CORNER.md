# MACH-SHARP-CORNER

**Check.** concave edge along a tool axis between two walls, flat or round (the angle is taken at the edge, and a round wall that runs on smoothly has none; CamCraftLabs#1635), zero radius, in a closed void (a pocket, a slot end, a window), or open on two sides (an L outline, crossed ribs) when no allowed direction can cut it from the side and the smallest tool leaves at least 0.1 mm in it (CamCraftLabs#1356). In a closed void, too, a bend of less than 50 degrees counts only from that 0.1 mm on (CamCraftLabs#1636). Two fixes, both offered by Apply fix: round the corner (first for a plain pocket), or a corner relief, a round cut that goes past the corner (first when something square has to fit there: a body of the design does, the settings say so, or the closed pocket is deeper than the smallest tool reaches; CamCraftLabs#1285): [machinability.md](../machinability.md#apply-fix)

**Severity.** will fail
