# MACH-HOLE-EDGE

**Check.** the least web between a hole, or the round end of a slot, and a side of the part, and between two holes (CamCraftLabs#612, CamCraftLabs#1618, CamCraftLabs#1620). The web is the shortest way from the wall of the hole to the other side, at every depth of the hole and in every direction, also from the rim of one hole to that of another that is not as deep. The finding names the hole, the web and the side face or the second hole

**A side that leans.** Where the hole and a leaning side end at the same flat face, the web is taken square to the side: the way across that face times the cosine of the lean. The same for two holes in a V. This is less than what a caliper reads across the face: 0.70 mm across beside a side that leans 44 degrees is a web of 0.50 mm, and 0.60 mm across at 60 degrees is 0.30 mm. The rim of a countersink counts with the way across, as the rim that it is

**What counts as the hole.** all its walls on one axis: the bore, a step, a counterbore, a countersink, a drill point, a round rim, and a hole that is a cone alone, each with its radius at that depth. The hole is named by its narrowest bore, or by the wide end of a cone alone. A round cut that is no whole hole is measured in the same way and named "rounded slot or cut": the end of a slot, and a hole that is open at a side of the part, from an arc of 20 degrees on. The flat walls of a slot are MACH-THIN-WALL's, and so is the floor between two flat hole ends in line

**What counts as a side.** a flat face, a cylinder or a plain cone that leans up to 75 degrees from the hole, also the end of a slot. A flatter face is a top or a floor. Two holes may lie at any angle to each other. The numbers come from the exact surfaces, not from the mesh. One hole gives one finding, for its least web

**A round face that the hole itself opens on**, for example a cross hole near the skin of a bar. At the mouth the web always runs out to nothing, so it counts where it is square to both surfaces: 0.50 mm for a D6 hole 11.5 mm off the middle of a D30 bar

**Not measured.** a side with another shape (a free surface, a sphere, the round of a torus, a cone whose axis cannot be told). When such a face is within about `min_wall` of a hole, the panel, the reply of `rate` (`not_measured`), the reports and the web page say so with the reason and the web read from the mesh, which can be off by 0.1 mm. That is no finding and takes no points, and the part is "Not ready: check incomplete"

**Left out.** a chamfer or a round between the side and the face that the hole ends at, when it is no more than half as deep as the hole or the side: it takes the edge off, and the web is the one to the side below it. The folds of MACH-CLOSED-FOLD, and holes that meet. The bore of a MACH-THIN-CYL-WALL tube gets a finding only for a web thinner than that finding tells, for example when the bore is off the middle. A hole whose wall is written as a free surface is not seen as a hole

**Severity.** costly (web under `min_wall`), note (hole centre under 1.5 x D from a flat side face along the hole, when no web of the hole is under `min_wall`: a strength rule for joints, not a cutting rule)

**Order of work.** For a web under `min_wall` to a side face that is cut (not a face of the stock block), a fix says to drill first and cut that side after that, when the hole is not too deep from the block's face (CamCraftLabs#1291). Not for the note, which is about strength, not for two holes, and not for the end of a slot
