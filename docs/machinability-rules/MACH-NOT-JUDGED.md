# MACH-NOT-JUDGED

**Check.** a round hole smaller than the smallest tool, where a flat of the mesh on one of its rims comes nearer to the axis than half the radius (CamCraftLabs#1617): such a mesh does not tell whether a drill comes down, so the walls get no MACH-UNDERCUT. The half is our own bound. The STEP reader of the pages and the plugins stays far above it (0.87 at the least, for holes on slopes of up to 89 degrees); a mesh from another reader can be this coarse. The same note stands where a body over the hole has a round edge that only the mesh tells (that of a cone, for example), and this edge runs so near to the rim that the error of the mesh decides whether it reaches into the way of the drill

**Not seen, and nothing is said.** A rounded throat (a torus about the axis) or a freeform side that bulges a little into the way of the drill: the mesh of such a surface lies inside its metal. A D10 bore under a throat of D9.87 (0.065 mm, 1.3 % of the radius) gets no word. Of 1,189 random throats 63 were missed, all of them less than 2 % of the radius inside the hole, and none of the 709 from 2 % on ([#1659](https://github.com/mkinney/CamCraftLabs/issues/1659))

**Severity.** note, no points
