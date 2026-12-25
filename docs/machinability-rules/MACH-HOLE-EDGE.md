# MACH-HOLE-EDGE

**Check.** web between a hole and a flat side face parallel to its axis, or between two holes with parallel axes over their common depth (CamCraftLabs#612). The side face must be the first face beside the hole over some part of its depth, however short (from 0.001 mm), in any direction around the axis; a face that starts beside the hole (a step, a pocket corner) is measured at its nearest edge. Holes that break out of the side (a notch: the hole has no wall where the side face lies) and the bores of MACH-THIN-CYL-WALL tubes are left out. The finding names the hole, the web and the side face or the second hole

**Severity.** costly (web under `min_wall`), note (hole centre under 1.5 x D from a side face: a strength rule for joints, not a cutting rule)

**Order of work.** For a web under `min_wall` to a side face that is cut (not a face of the stock block), a fix says to drill first and cut that side after that, when the hole is not too deep from the block's face (CamCraftLabs#1291). Not for the note, which is about strength, and not for two holes
