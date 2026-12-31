---
issue: 1667
summary: "Moldability 0.4.1 (patch: checks of scripts at the same time no longer stop each other or read another part; needs SolidCraft 0.78.0; no check changed, no new permission; the notes say nothing about other languages)"
---

## CamCraftLabs#1667 - Moldability 0.4.1

**Decided.** A patch step by the rule of CamCraftLabs#708, because there is no new check. The section, dated
2026-12-31, is what `publish.py` publishes as the release notes. It has the repair of CamCraftLabs#1631 (pull
request CamCraftLabs#1653), what a user meets when two checks from the form save at the same moment (CamCraftLabs#1662),
and the new minimum.

**SolidCraft 0.78.0 is the minimum** (CamCraftLabs#1605), up from 0.77.0. The notes say it first. The plugin asks for
no new permission and no new command.

**A changed behaviour is named as one.** In 0.4.0 the check of a script was drawn in the user's panel and its settings
were saved. Now it keeps nothing ([1631-a-call-keeps-nothing.md](1631-a-call-keeps-nothing.md)). Who used a script to
fill the panel notices that, so the notes do not hide it under "Fixed". The notes promise the selection only for a
check, a fix and a report with settings: a script's **Make mold** still clears it when it has made the mold
(CamCraftLabs#1678), and this release does not change that.

**Dropped.** From the notes: the entry on the short reason in two other languages, and the new translation
(CamCraftLabs#1107), for the reason in [1593-moldability-040.md](1593-moldability-040.md): the notes say nothing about
other languages until SolidCraft can show a plugin's translations. Also CamCraftLabs#1652, CamCraftLabs#1655 and
CamCraftLabs#1661: a user of Moldability notices nothing of them, because the mold checks call none of the code that
they change in `crates/machinability`. The released fragments of the plugin's `changelog.d/` are removed; the mold
crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.

**Cost to change.** The version, its test and the section; after the release, only a new version.
