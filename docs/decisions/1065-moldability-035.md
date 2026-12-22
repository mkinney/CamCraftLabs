---
issue: 1065
summary: "Moldability 0.3.5 (patch: a solid part's length is no main wall, equal wall steps are one finding, no new SolidCraft permission)"
---

## CamCraftLabs#1065 - Moldability 0.3.5

**Decided.** A patch step: no new check and no changed limit since 0.3.4. Two wall checks report less
that is wrong or repeated (CamCraftLabs#1034, CamCraftLabs#967). The new section, dated 2026-12-22, is
what `publish.py` publishes as the release notes. Its numbers come from the plugin's own check of the
fluted cup and of a solid block, at the 0.3.4 commit and at this one: the plugin reads the cup from
STEP and lists 7 wall steps, where the tests of the `mold` crate, on the stored B-rep, have 4.

**Dropped.** The two waiting entries on the German catalog: a user cannot see it until SolidCraft tells
plugins the user's language. The reference data of three silicones (PR 1032): no dialog choice or
process of the plugin uses it. The one-piece silicone mold (CamCraftLabs#966): the plugin has no
silicone process.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
