---
issue: 1374
summary: "Moldability 0.3.10 (patch: no false main walls finding on the foot ring of an even cup, partial wall steps in one row, fixes that name the part's body; check-part refuses a moved component; one kind of closed box loses a right MOLD-WALL-VAR, and the notes say so)"
---

## CamCraftLabs#1374 - Moldability 0.3.10

**Decided.** A patch step: no new check and no changed limit since 0.3.9. The new section, dated 2026-12-26,
is what `publish.py` publishes as the release notes. Its numbers come from the plugin's own check at 8d586126,
the commit that v0.3.9 was built from, and on main at 47226378, on the same files: the stored STEP parts, and
parts made in SolidCraft 0.61.0 for this comparison, each straight and at an angle.

**One right finding is still lost, and the notes say so.** The channels that lost their MOLD-WALL-VAR by the
rule of CamCraftLabs#1284 have it again since CamCraftLabs#1365. What stays lost is the limit that the decision
file of CamCraftLabs#1365 accepts: a narrow box, or a channel with both ends closed for a part of their height,
with a slot under its thick base that stops before the ends. On the parts of this comparison MOLD-WALL-UNIFORM
stays there. The review of the release found others of this kind that get no wall finding at all, for example a box
40 x 8 mm with walls of 2.5 mm, a base 5 mm thick and a slot 28 x 2 mm, 2.5 mm deep.

**No new permission.** `component.list` (CamCraftLabs#1321) is one more command in the manifest. The permissions are
those of 0.3.9.

**`check-part`.** The false MOLD-STRIP of CamCraftLabs#1304 does not show with the mesh of SolidCraft 0.61.0. The
entry rests on the lists of SolidCraft 0.68.0 that are stored in `data/mold/check-part`, read by both
versions, straight and at 17, 30 and 45 degrees.

**Dropped.** From the notes: `mold stretch` (CamCraftLabs#1275), a command of the `mold` tool that is not in the
panel, and the texts of CamCraftLabs#1107, because the panel and the findings look the same. The rims of wheels
(CamCraftLabs#1213) are in the 0.3.9 section already. The released fragments of the plugin's `changelog.d/` are
removed; the mold crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
