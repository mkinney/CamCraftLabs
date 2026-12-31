# MACH-HOLE-EDGE

**Check.** the least web between a hole, or the round end of a slot, and a side of the part, and between two holes (CamCraftLabs#612, CamCraftLabs#1618, CamCraftLabs#1620). The web is measured across the axis of the hole, from its wall to the first face beside it, at every depth of the hole and in every direction. The finding names the hole, the web and the side face or the second hole

**What counts as the hole.** all its walls on one axis: the bore, a step, a counterbore, a countersink, a drill point, a round rim, and a hole that is a cone alone. The least web counts wherever it is along the hole. The hole is named by its narrowest bore, or by the wide end of a cone alone. A cut of about half a circle or more that is no whole hole (170 to 300 degrees: the end of a slot) is measured in the same way and named "rounded slot or cut"; the flat walls of the slot are MACH-THIN-WALL's

**What counts as a side.** a flat face, a cylinder or a plain cone that leans less than about 45 degrees from the hole, also the end of a slot. Two holes may lie at any angle to each other. The numbers come from the exact surfaces, not from the mesh. One hole gives one finding, for its least web

**Not measured.** a side with another shape (a free surface, a sphere, the round of a torus, a cone whose axis cannot be told). When such a face is within about `min_wall` of a hole, the panel, the reply of `rate` (`not_measured`), the reports and the web page say so with the reason and the web read from the mesh, which can be off by 0.1 mm. That is no finding and takes no points, and the part is "Not ready: check incomplete"

**Left out.** holes that break out of the side (a notch: the hole has no wall where the side face lies), the bores of MACH-THIN-CYL-WALL tubes, the folds of MACH-CLOSED-FOLD, and holes that meet. The web along a slope can be a little thinner than the web across the hole: a side that leans 10 degrees makes 0.67 mm across into 0.66 mm

**Severity.** costly (web under `min_wall`), note (hole centre under 1.5 x D from a flat side face along the hole, when no web of the hole is under `min_wall`: a strength rule for joints, not a cutting rule)

**Order of work.** For a web under `min_wall` to a side face that is cut (not a face of the stock block), a fix says to drill first and cut that side after that, when the hole is not too deep from the block's face (CamCraftLabs#1291). Not for the note, which is about strength, not for two holes, and not for the end of a slot
