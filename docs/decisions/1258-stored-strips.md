---
issue: 1258
summary: "The strips of the SolidCraft plugins are stored pictures; the models of the Machinability and Moldability parts are not in the repository"
---

## CamCraftLabs#1258 - stored pictures for the strips of the plugins

**Decided.** Each plugin has three stored pictures in `scripts/site/strips/<name>/`, shown on `/plugins/`; the page `/machinability/` shows those of its plugin at the top, in place of the picture that the build made. The pictures of the motor mount and of the cover are public; the SolidCraft models of these two parts, and the scripts that draw them, are not in the repository. The README of the folder says so.

**Why.** Three pictures of one part (as it is, with the finding, after the tool) say what a plugin does without reading. For the page `/machinability/` this departs from [CamCraftLabs#1490](1490-page-pictures.md), which keeps no stored picture because a stored one can go stale. The small picture on the home page and the pictures of the other tool pages are still made at each build.

**Dropped.** A check at each build that the stored pictures still show what the tools say: it needs the models. The strip at the top of `/moldability/`: it ends with a mold, and only the plugin makes molds, the page does not.

**Cost to change.** When the rule for square corners or for thick ribs changes, someone must look at the stored pictures and replace them by hand; no test fails. To go back to a picture made at each build, take the page out of `STRIPS` in `scripts/site/heroes.py`.
