---
issue: 1072
summary: "Moldability 0.3.6 (patch: the default parting plane goes up over a rounded lower edge, fewer false undercuts, near wall steps keep their own findings, no new SolidCraft permission)"
---

## CamCraftLabs#1072 - Moldability 0.3.6

**Decided.** A patch step: no new check and no changed limit since 0.3.5. The default parting plane and
the undercut check changed (CamCraftLabs#971), and so did the grouping of wall steps
(CamCraftLabs#1059). The new section, dated 2026-12-22, is what `publish.py` publishes as the release
notes. Its numbers come from the plugin's own check of the same STEP files at the 0.3.5 commit and at
this one. The section also names what the change does not do: two cases where the plane is not raised,
and a very small hook on a curved face that can now be missed (CamCraftLabs#1071).

**Dropped.** The coarse face tolerance of CamCraftLabs#1071, which can hide a small hook in `mold check`:
the plugin's STEP reader gives every face a tolerance of 0, so a plugin user cannot meet it. For the
same reason the section does not claim the keychain result of CamCraftLabs#971: it was tested on the
other reader's output, not through the plugin. The example parts (CamCraftLabs#970): they are test data.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
