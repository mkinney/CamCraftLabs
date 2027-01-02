# MACH-NOT-JUDGED

**Check.** a round hole smaller than the smallest tool, where a flat of the mesh on one of its rims comes nearer to the axis than half the radius (CamCraftLabs#1617): such a mesh does not tell whether a drill comes down, so the walls get no MACH-UNDERCUT. The half is our own bound. The STEP reader of the pages and the plugins stays far above it (0.87 at the least, for holes on slopes of up to 89 degrees); a mesh from another reader can be this coarse. The same note stands where a body over the hole has a round edge that only the mesh tells (that of a cone, for example), and this edge runs so near to the rim that the error of the mesh decides whether it reaches into the way of the drill

**The rule.** Nothing is said about such a hole only after a proof that its drill has a free way. The proof looks at each face of the part that comes to the circle of the drill over the wall. It holds when all of these are of a kind whose true shape the check knows, and when the true edge of each was compared with the circle and lies outside it:

- a plane, or a cylinder along the hole or across it;
- a cone, a ball or a round mouth about the axis of the hole, whose least radius is worked out from the STEP file;
- a ball beside the axis, where the line half way up it, at which its shadow ends, stays out of the circle.

An edge is known when it is straight, a level arc of a cylinder along the hole, or lies on the wall of the hole, of a wider step or of such a cone, ball or round. Any other edge must stay further from the circle than an arc can rise over one step of the mesh: 5 % of the step, 0.1 mm at the most

Metal that is surely in the way is MACH-UNDERCUT: a true point or a straight edge of a face in the circle, for example. Everything else is not judged, and never nothing: a torus or a cone beside the axis, a B-spline or a face that was not read, when it comes to the circle or as near to it as its mesh may be off (0.1 mm, or 2 % of the radius of a torus when that is less), and a rounded throat in the hole that reaches in by less than the mesh shows. So a hole that is free can be not judged when a face of such a kind touches its rim or ends less than 0.1 mm beside it

**What the proof does not see.** A thing that reaches into the circle by less than 0.001 mm, or by less than 0.1 % of the radius on a hole over D2

**Severity.** note, no points
