---
issue: 1015
summary: "Moldability 0.3.4 (patch: four small presses, reply schema 1, no new SolidCraft permission); Machinability waits"
---

## CamCraftLabs#1015 - Moldability 0.3.4

**Decided.** A patch step: no new check and no changed limit since 0.3.3. The `changelog.d/` entries move
into the new section, dated 2026-12-22, which `publish.py` publishes as the release notes. The six
entries of #711 are one line there, because a user sees no difference.

**Dropped.** A Machinability release in the same step. Its only waiting entry is the German catalog,
and a user cannot see it until SolidCraft tells plugins the user's language.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
