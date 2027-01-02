---
issue: 961
summary: "mold shell looks at the rigid shell of a silicone mold: the halves come off in the order given, each place that reaches over a half by more than 0.2 mm is a finding (RESIN-SHELL) with its size, and missing draft is shown without a limit"
---

## CamCraftLabs#961 - Whether the mother mold comes off

**Decided.** A command of its own, `mold shell`, that takes the silicone and each half of the shell as a file.

1. The halves come off in the order in which they are given, each in one straight line. What stands in the way is looked for in the silicone and in the halves that are still there.
2. A half is held where a surface of a body that stays lies over it, seen along the pull. The size of a hook is how far that place must go to the side until nothing of the half is under it, without going through the half. A ledge that rises on the way, up to 75 degrees, is climbed, so a pull a little off the axis does not change the size; that way counts only when it ends at the body that is held, not at the outside of the half. When every side is closed, the shortest way through the half to that body is taken.
3. A hook of more than 0.2 mm is a finding, `RESIN-SHELL`, costly. The 0.2 mm is twice the deflection of the reader's mesh, one for each body. It is no limit on the undercut: no source was found for one, so the finding shows the size and the user judges it.
4. Draft is shown and is no finding. The share of the surface on the silicone with less than 1 degree is named with its faces; the 1 degree is our own cut.
5. Without a pull, the best of X, Y and Z is taken: the least surface that is held, then the way that the half's surface on the silicone looks away from most. The text says that the way was chosen.
6. A half that does not lie on the silicone stops the command with an error. Bodies in other coordinates would else pass as free.

**Why.** CamCraftLabs#961 asks to check the inner surface of the shell for undercuts and draft along the pull of each half.

**Dropped.** The undercut check of `mold check`: it is for one part between two halves with one parting plane, and holds a point against its own body only. A draft limit from the tables for metal or epoxy molds: they are for plastic against a rigid wall. A note instead of a finding for silicone, because it is soft: a deep hook does stop the shell, and no source says from which depth. Directions other than X, Y and Z in the search: the user gives them with `--pull`.

**Limits.** No tilting, no two moves. A hook smaller than the distance between the points can be missed on a large body.

**Cost to change.** The plugin's silicone process can call `shell::shell` with the bodies of the open design. A limit needs a source and one line in the rule table.

## After a review (2026-12-29)

**Decided.** A place that leans the wrong way is in the share with no draft. A point of a half looks at the silicone, so it has draft when it looks against the pull, and it leans the wrong way when it looks along the pull. Point 4 counted only the places within 1 degree of the pull on both sides. So a wall with 1.1 degrees the wrong way over 10 mm, which hooks by 0.19 mm, was neither a finding (point 3: 0.2 mm) nor in the share, and the half read as clean. Now each place with less than 1 degree of draft counts, also below zero, and the text says that the half catches on a face that leans the wrong way.

**Limits.** A face that is held outright, as the floor of a tray that is pulled up through its silicone, is in the share too. It is a finding as well.
