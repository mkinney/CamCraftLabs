---
issue: 1162
summary: "Moldability 0.3.7 (patch: the default parting plane goes up over a rounded lower edge in more cases, sharp edges and roundings are judged from the exact surfaces of the part, fewer false wall findings, the plugin's texts in one catalog per language; no new check, no changed limit, no new SolidCraft permission)"
---

## CamCraftLabs#1162 - Moldability 0.3.7

**Decided.** A patch step: no new check and no changed limit since 0.3.6 (`data/mold/rules.json`,
`materials.json` and `processes.json` are unchanged). What a user of the plugin sees changed in
three families: the default parting plane goes up over a rounded or chamfered lower edge in more
cases (CamCraftLabs#1071, CamCraftLabs#1097); sharp edges and roundings are judged from the exact
surfaces of the part, not from the mesh (CamCraftLabs#1064, CamCraftLabs#1078, CamCraftLabs#1081);
and false wall findings are gone from MOLD-WALL-VAR (CamCraftLabs#1068, the bar width of
CamCraftLabs#1099, CamCraftLabs#1100) and from MOLD-WALL-UNIFORM (CamCraftLabs#1060,
CamCraftLabs#1061, CamCraftLabs#1062, CamCraftLabs#1098). The plugin's texts are now in one
catalog per language, with complete German and Dutch catalogs that ship but are not shown yet
(CamCraftLabs#1107). The new section, dated 2026-12-23, is what `publish.py` publishes as the
release notes. Its numbers come from the plugin's own check of the same STEP files under
`data/mold`, four settings each (injection along +Z, -Z and +X, gravity casting along +Z), at the
0.3.6 merge commit and at this one.

**Dropped.** The rest of CamCraftLabs#1099 (a narrow tapered edge on a 3 mm strip missed at 2 and
1 mm, and a short thick end on a bar with no finding at 1 mm): it is still open, and its fix is
not in this release, so the section claims only the bar width. The flat-facet rounding of
CamCraftLabs#1097 and the coarse mesh of a drafted round wall are limits written down in
`docs/mold.md`, not fixed; the section names the first and tells the user to type the height.
The example parts and the freeform test parts of CamCraftLabs#1081: test data.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on
main first. The release is published from the merge commit of this change, which only a
maintainer can make: this PR does not merge, tag or publish.
