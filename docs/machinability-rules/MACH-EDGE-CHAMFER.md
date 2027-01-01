# MACH-EDGE-CHAMFER

**Check.** chamfer on an outside edge (a narrow plane between two plane faces, or a cone round a tool direction), or countersink in a round hole up to 32 mm (CamCraftLabs#1619), with its angle, width, length and side (CamCraftLabs#425). The angle of a cone is that of its surface, not of its mesh; the point that a drill leaves in a blind hole is neither (MACH-HOLE-POINT looks at its angle), and so is the cone of a drill's point between two sizes of a stepped hole. A chamfer at the angle of a stock chamfer tool (60, 82, 90, 100 or 120 degrees included; a 45 degree chamfer is a 90 degree tool) is no finding: it is a tool line under the part's facts, for example `90 deg chamfer mill from the top, 1 pass per edge` or `90 deg countersink from the top`

**Severity.** costly (any other angle: many 3D passes, or a flat chamfer with the part tilted)
