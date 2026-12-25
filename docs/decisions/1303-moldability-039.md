---
issue: 1303
summary: "Moldability 0.3.9 (patch: whole boss heights on rounded tops, no false strip finding on a narrow step in the panel, fixture bodies left out; one more SolidCraft command, file.export, and no new permission)"
---

## CamCraftLabs#1303 - Moldability 0.3.9

**Decided.** A patch step: no new check in the panel and no changed limit since 0.3.8. The boss height of
MOLD-BOSS and MOLD-BOSS-GAP (CamCraftLabs#1229), the test for what holds a part in the mold
(CamCraftLabs#1231) and the bodies that are checked (CamCraftLabs#1085) changed. The new section, dated
2026-12-25, is what `publish.py` publishes as the release notes. Its numbers come from the plugin's own
check at 05533b9f, the commit that v0.3.8 was built from, and on main at e83e3c57, on the same STEP files:
the stored parts, and parts made in SolidCraft for this comparison, each straight and at an angle. The
stored parts give the same at eda2352d, the base of this release. The entries on fixture bodies and on
`check-part` were checked with the installed plugins in SolidCraft 0.68.0.

**The foot ring is not in the notes as an improvement.** The entry of CamCraftLabs#1230 in the mold crate says
that some cups lose a false MOLD-WALL-VAR. Its tests also use a sample spacing of 2 mm. The plugin asks for
1 mm, which the check widens on large parts, and there no cup, tray or wheel of the comparison changed: also
not the cup of CamCraftLabs#1203, which has no finding in either version, and not the tray of the 0.3.8 notes.
So the notes keep the known fault (CamCraftLabs#1284) and promise nothing.

**Faults that the notes name.**
- A click on a finding selects a face of the wrong body when a `Fixture: ` body of the user comes before the
  part (CamCraftLabs#1250). This is new since 0.3.8, which checked such a body with the part.
- **Round corners** stops with an error when an edge of a `Fixture: ` body lies on an edge of the part
  (CamCraftLabs#1305). 0.3.8 refused every design with such a body.
- `check-part` still gives the false MOLD-STRIP on a narrow step (CamCraftLabs#1304), as in 0.3.8.

**Permissions.** `plugin.json` differs from the published v0.3.8 in `version` and in one more command,
`file.export`. The command group (`file`), the folder and the memory are the same.

CamCraftLabs#1228 (`check-part`) is in the 0.3.8 download, because it was merged before the commit that v0.3.8
was built from, but not in its notes. This section names it and says so.

**Dropped.** From the notes: `mold air` and `mold stretch` (CamCraftLabs#1218, CamCraftLabs#1219), which are
commands of the `mold` tool and not in the panel; the texts of CamCraftLabs#1107, because the panel and the
findings look the same. The three released fragments of the plugin's `changelog.d/` are removed; the mold
crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
