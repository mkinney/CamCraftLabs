---
issue: 1593
summary: "Moldability 0.4.0 (minor: three new casting checks and a new panel; needs SolidCraft 0.77.0; no new permission; tried in the window with two designs; the notes say nothing about other languages)"
---

## CamCraftLabs#1593 - Moldability 0.4.0

**Decided.** A minor step by the rule of CamCraftLabs#708, because there are new checks: `CAST-CORE-FLOAT`,
`CAST-THIN-SAND` and `CAST-THIN-FEED` (CamCraftLabs#1406). The panel is new too (CamCraftLabs#1386,
CamCraftLabs#1415, CamCraftLabs#1498). The section, dated 2026-12-30, is what `publish.py` publishes as the
release notes. Its numbers come from the plugin's own check at 2654fe72, the commit that v0.3.10 was built from,
and on main at 04bbbab6, on the same files. Two kinds of right `MOLD-WALL-VAR` findings are still lost, and the
notes say so: a thick end with a large chamfer on its top edge (known limit of CamCraftLabs#1436), and a tapered
thick end over a lap lip about 0.6 times as thick as the end, or thicker (CamCraftLabs#1578).

**The window comes before the release.** The panel changed in every part since 0.3.10, and the click sequences of
the CI see only the replies, with the name of a second design that is not open. So the case with two open designs was
tried in the window. [The first trial](https://github.com/mkinney/CamCraftLabs/issues/1593#issuecomment-8240252452)
(SolidCraft 0.77.0) found that buttons of an earlier check stayed on after a check of a second design.
CamCraftLabs#1597 repaired it, and
[the second trial](https://github.com/mkinney/CamCraftLabs/issues/1593#issuecomment-8244829778) (SolidCraft 0.78.0,
`main` at 71ee42907) found every point right, a new design in the open workspace included (CamCraftLabs#1563). It was
before CamCraftLabs#1600, which only the tests and the CI have seen; the notes name the limit that is left.

**SolidCraft 0.77.0 is the minimum** (CamCraftLabs#1338, CamCraftLabs#1581), up from 0.60.2. The notes say it first.
The plugin asks for no new permission, and for one command less, `file.export`.

**The README** explains the three new checks, as CamCraftLabs#708 asks, and names the buttons and tabs as the panel
has them now. Its pictures stay and still show 0.3.0, as the README says.

**Dropped.** From the notes: the language setting (CamCraftLabs#1504) and the separate entries about translated
texts. The notes, the Workshop page and the short description say nothing about other languages until SolidCraft can
show a plugin's translations, as [708-workshop-listing-v2.md](708-workshop-listing-v2.md) has it for the Workshop
page. The README, which is the manual, keeps one line under "Limits": every language but English is a machine
translation that no native speaker has reviewed, the safety lines included. Also dropped: the commands
`mold bubbles`, `mold finished` and `mold shell` (CamCraftLabs#961), which are not in the panel; and faults that
came and went between the two releases. The released fragments of the plugin's `changelog.d/` are removed; the mold
crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
