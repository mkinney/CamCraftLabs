## CamCraftLabs#640 - machinability: a counterbore that does not fit a standard cap screw (MACH-CBORE)

**Decided.**

1. **A new note rule, MACH-CBORE.** A counterbore is two coaxial hole groups that meet at a flat step square to the axis, with the larger bore on the side the step faces. The clearance hole names the screw: a socket head cap screw whose clearance hole fits it, from 0.1 mm under the close-fit drill to 0.1 mm over the normal-fit drill (our own slack, so a D6.6 hole is an M6 hole). The counterbore must then be that screw's counterbore diameter within 0.25 mm (the issue's own tolerance) and at least as deep as its head. A clearance hole that fits no screw, such as a bearing seat, gives no finding. When several screws fit the hole, one that the counterbore also fits clears it.
2. **One finding per counterbore.** A wrong diameter names the nearest screw and adds "It is also ... deep, less than the ... head" when the depth is short too. A right diameter that is too shallow gives the depth finding. Both say "if this is for a cap screw" and stay notes, as the issue says.
3. **Data: `data/machinability/counterbores.json`.** Both tables of the issue (metric, Machinery's Handbook 31st ed. p. 1744; inch 1960 series, p. 1815): close and normal clearance drill, counterbore diameter, and head height. Numbers only, no table text. The head height is the nominal diameter: a socket head cap screw's head is as high as its body, metric and 1960 series. The countersink column is left out, since no check uses it.
4. **What is checked.** The rule cites the two pages that the issue read (`source_checked: true`, like the other rules filed from the library). The M6 and M8 rows are the issue's numbers. The other rows were written by the job that made this rule without the book at hand, from the widely published standard table; each table says `"checked": false` until someone reads them against the page.

**Why.** The issue's examples: D6.4/D11.25 x 6.5 passes, D6.6/D10 is a note, D8.4/D14.25 x 3 is a note (too shallow), D22 over D15 passes.

**Cost to change.** A row or a tolerance: one value in `counterbores.json`. Another fastener (a button head or a flat head with a countersink): another table there and a match in `cbore.rs`.
