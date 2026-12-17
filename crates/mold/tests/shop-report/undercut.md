# Moldability report: undercut.brep.json

No score: cannot be made as designed.

## Settings

| Setting | Value |
|---|---|
| Process | injection |
| Material | pp |
| Pull | +Z |
| Parting plane | 0.00 mm |
| Nominal wall | 2.00 mm |

## Findings

5 findings, the most serious first.

1. **will fail** `MOLD-UNDERCUT`: Face that the pull cannot release: faces F11, F12, F13, F14 cannot leave the mold along the pull
   - Faces: face 11, face 12, face 13, face 14
   - Fix: Open the feature toward the pull (a slot through the wall, or an inclined wall).
2. **costly** `MOLD-DRAFT`: Face without enough draft: outside (cavity) faces F1, F2, F3, F9 have 0.00 deg of draft along +Z
   - Faces: face 1, face 2, face 3, face 9
   - Fix: Add draft to 0.5 deg about the parting plane.
3. **costly** `MOLD-DRAFT`: Face without enough draft: inside (core) faces F6, F7, F8, F10 have 0.00 deg of draft along +Z
   - Faces: face 6, face 7, face 8, face 10
   - Fix: Add draft to 1 deg about the parting plane.
4. **costly** `MOLD-CORNER`: Sharp inside corner: 8 sharp inside edge(s) between faces F5, F6, F7, F8, F10
   - Faces: face 5, face 6, face 7, face 8, face 10
   - Fix: Round the inside corner to about half the wall and the outside corner to that plus the wall.
5. **costly** `MOLD-CORNER`: Sharp inside corner: 4 sharp inside edge(s) between faces F11, F12, F13, F14
   - Faces: face 11, face 12, face 13, face 14
   - Fix: Round the inside corner to about half the wall and the outside corner to that plus the wall.
