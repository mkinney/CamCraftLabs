---
issue: 1206
summary: "Machinability 0.5.0 (the ways to hold each setup and the vise width setting, 2 t punched holes in alloy and stainless sheet, no new SolidCraft permission)"
---

## CamCraftLabs#1206 - Machinability 0.5.0

**Decided.** A minor step, because there is a new feature: the ways to hold each setup, with the vise
width as a setting (CamCraftLabs#1084). The section also has the changed choice of the vise faces and
the MACH-HOLD answer for parts that lie at an angle in the design (CamCraftLabs#1084), the 2 t limit
for punched holes and the finishing text (CamCraftLabs#589), and the small changes on freeform faces
from the reader (CamCraftLabs#1081, a change made for the mold checks that this plugin shares). The
section, dated 2026-12-24, is what `publish.py` publishes as the release notes.

The notes do not say that the angle no longer matters. Only the face to sit on is measured along its
own edges; the faces of the stock are still found along the axes of the file, so a part at an angle can
get a MACH-HOLD that the same part lying straight does not get. The notes tell the user to lay the part
along the axes.

The notes say that the advice names what to try and what to check, and is no promise that the part
will hold. They name its known limits, CamCraftLabs#1201 and CamCraftLabs#1202, which are open at this
release.

**Dropped.** From the notes: the translated texts and the text ids (CamCraftLabs#711,
CamCraftLabs#1106), because SolidCraft does not tell a plugin the user's language and the panel stays
English. The false MACH-HOLD on a disc with a flat or a slot in its top is not named on its own: it
was not compared with 0.4.2 for this release, and the entry on parts at an angle covers what CamCraftLabs#1084
measured. The command-line and MCP names of the vise width, because the notes are for the plugin. The
five released fragments of the plugin's `changelog.d/` are removed; the crates it is built from have
none.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main
first. The new test `crates/machinability-plugin/tests/version.rs` holds the version and the newest
changelog section together.
