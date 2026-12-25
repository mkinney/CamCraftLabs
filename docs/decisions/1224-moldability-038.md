---
issue: 1224
summary: "Moldability 0.3.8 (patch: the check-part entry for other plugins, the default parting plane goes up on round parts with a hole or a recess, no false strip finding on rounded ends, main walls found again behind a taper, whole boss heights, no new SolidCraft permission)"
---

## CamCraftLabs#1224 - Moldability 0.3.8

**Decided.** A patch step: no new check in the panel and no changed limit since 0.3.7. The default
parting plane (CamCraftLabs#1173), the test for what holds a part in the mold (CamCraftLabs#1169),
MOLD-WALL-VAR (CamCraftLabs#1170, CamCraftLabs#1177, CamCraftLabs#1183, CamCraftLabs#1194,
CamCraftLabs#1203) and the boss height of MOLD-BOSS and MOLD-BOSS-GAP (CamCraftLabs#1112) changed. The
new section, dated 2026-12-24, is what `publish.py` publishes as the release notes. Its numbers come
from the plugin's own check at 58a2260a, the commit that v0.3.7 was built from, and at 03df5fd5, on the
same STEP files: the stored parts, and parts made in SolidCraft for this comparison, each straight and
at an angle.

The notes say what that check shows, also where an entry of the mold crate says more. The plugin's
mesh is not the one of the crate's tests, and these faults stay:
- some rounded boss tops are still left out of the height, also that of the medallion
  (CamCraftLabs#1229),
- the width of a low foot ring is still a MOLD-WALL-VAR finding on some cups, as in 0.3.7, and on a few
  shallow trays it is a new false one (CamCraftLabs#1230),
- a narrow step on a round part can still get a false MOLD-STRIP, as in 0.3.7 (CamCraftLabs#1231).

CamCraftLabs#1053 is in the 0.3.7 download, because it was merged before the release commit, but not in
its notes. This section names it and says so.

**Fragments.** CamCraftLabs#1228 (`check-part`) merged into main before the release merge commit, so the
0.3.8 download holds it. Its entry is in the 0.3.8 section and its `changelog.d` fragment is gone, so the
next release does not announce it as new. The built `plugin.json` then differs from the published v0.3.7
zip in `version`, in the entry `check-part` and in the command `model.mesh`; the permissions are the same,
checked with SolidCraft 0.68.0 on the merged manifest. The plugin's other fragment
(`1085-fixture-bodies`, CamCraftLabs#1085) merged after the release commit and waits for the next release.

**Dropped.** From the notes: the commands `mold air` and `mold stretch` (CamCraftLabs#961,
CamCraftLabs#970), which are not in the panel; the texts of CamCraftLabs#1107, because the panel and the
findings look the same; CamCraftLabs#1177, a fault of CamCraftLabs#1053 that no part of the comparison
showed in 0.3.7; the wheel rim entry of CamCraftLabs#1183 and CamCraftLabs#1194, after the audit
of the release (CamCraftLabs#1224), because no sweep showed a change a user can see
(docs/decisions/1224-notes-audit.md). The mold crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
