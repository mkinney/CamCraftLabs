---
issue: 1338
summary: "Machinability 0.7.0 (the tab Make it, another way to make it, the corner relief, a part at an angle rated like the straight one; no new SolidCraft commands)"
---

## CamCraftLabs#1338 - Machinability 0.7.0

**Decided.** A minor step, because there are new features: the tab **Make it** (CamCraftLabs#1295),
another way to make the part (CamCraftLabs#1296), the corner relief (CamCraftLabs#1285) and the hints
for each setup (CamCraftLabs#1290 to CamCraftLabs#1294). The section, dated 2026-12-25, is made of the
17 waiting entries of the plugin and three that came in last (see the end), and is what `publish.py` publishes as the release notes.

The notes say where the angle of the part still matters. The rating with the tool from the top does not
change with a turn about the vertical axis; with the tool from the sides too it can, because the sides
are those of the design. The page **Make it** is not right for every part at an angle
(CamCraftLabs#1357), so the notes tell the user to lay the part along the axes first.

The notes name the known limits that are open at this release: CamCraftLabs#1255, CamCraftLabs#1311
(only for a slot with a bend or a branch), CamCraftLabs#1332, CamCraftLabs#1350, CamCraftLabs#1356 and
CamCraftLabs#1357. One of them is a finding that 0.6.0 gave on some parts at an angle and 0.7.0 does
not give: a sharp inside corner that is open on two sides (CamCraftLabs#1356). 0.6.0 never gave it on
the same part lying straight. The page **Make it** relies on the rating, so for such a part, an L
outline for example, it can give steps and no warning, and the end mill leaves its own radius in the
corner. The notes say so, at the promise that the page stops and in the limits.

The notes also tell the user to check the area of a suggested vise grip. That is a choice and not an
open fault: CamCraftLabs#1262 is closed, and [its decision](1262-firm-grip-fill.md) keeps that grip on
purpose.

The commands that the plugin asks for are the same as in 0.6.0, and the oldest SolidCraft version stays
0.60.2.

**Not as the fragments said.** The fragment of CamCraftLabs#1285 does not say that a design with several
bodies can get more findings and a lower score, because each body is now also checked alone. The
comparison with 0.6.0 showed it on nine stored parts, so the notes say it. The fragment of
CamCraftLabs#1212 says that a part at an angle is rated as the straight one; the notes add the limits
above.

**Dropped.** From the notes: the names of data files, reply fields and rule numbers, because the notes
are for users, and any word on other languages, because the panel stays English. CamCraftLabs#1324 is
not on `main` and not in this release, so CamCraftLabs#1255 is a known limit. The 17 released fragments
of the plugin's `changelog.d/` are removed. The fragments of the other crates wait for their own
releases.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main
first. `crates/machinability-plugin/tests/version.rs` holds the version and the newest changelog
section together.

## After the merge of the release PR

#1369, #1371 and #1372 were merged between the last look at the notes and the merge of #1360. Their three fixes are in the code of 0.7.0, while the notes still listed the same three points as known limits. So their entries moved into the 0.7.0 section and the limits #1313 and #1335 went. The limit #1311 stays for a slot with a bend or a branch, which still reads too wide at an angle. The notes published with 0.7.0 name only the bend; the branch was added here after the release (CamCraftLabs#1379), and an entry for the next release tells the users. The entries tell the change as a user of 0.6.0 sees it. The limit about depths names counterbores too, as two reviews of #1360 asked. Dropped: publishing from an older commit of `main` without the three fixes, because users would have to wait for them for no reason.
