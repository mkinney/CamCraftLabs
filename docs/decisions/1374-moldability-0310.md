---
issue: 1374
summary: "Moldability 0.3.10 (patch: no false main walls finding on the foot ring of an even cup, partial wall steps in one row, fixes that name the part's body; some channels lose a right MOLD-WALL-VAR, and the notes say so)"
---

## CamCraftLabs#1374 - Moldability 0.3.10

**Decided.** A patch step: no new check and no changed limit since 0.3.9. The new section, dated 2026-12-25,
is what `publish.py` publishes as the release notes. Its numbers come from the plugin's own check at 8d586126,
the commit that v0.3.9 was built from, and on main at 668043f3, on the same files: the stored STEP parts, and
parts made in SolidCraft 0.61.0 for this comparison, each straight and at an angle.

**A right finding is lost on some channels, and the notes say so.** The rule of CamCraftLabs#1284 takes the thick
base of some channels for a foot ring. Its known limits are in CamCraftLabs#1365. The comparison found more than
that issue names: a narrow channel with flush flanges loses its MOLD-WALL-VAR also when it stands straight and
is pulled along its walls (score 62 to 70), and one such channel is left with no wall finding when it is
pulled sideways. This release does not change the rule. Whether it waits for CamCraftLabs#1365 is for the
review and the owner to say; if the rule changes first, the entry in the notes goes.

**`check-part`.** The false MOLD-STRIP of CamCraftLabs#1304 does not show with the mesh of SolidCraft 0.61.0. The
entry rests on the lists of SolidCraft 0.68.0 that are stored in `data/mold/check-part`, read by both
versions, straight and at 17, 30 and 45 degrees.

**Dropped.** From the notes: `mold stretch` (CamCraftLabs#1275), a command of the `mold` tool that is not in the
panel, and the texts of CamCraftLabs#1107, because the panel and the findings look the same. The rims of wheels
(CamCraftLabs#1213) are in the 0.3.9 section already. The released fragment of the plugin's `changelog.d/` is
removed; the mold crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
