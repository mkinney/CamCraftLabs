---
issue: 1270
summary: "Machinability 0.6.0 (the button Show jaws, no vise on faces that do not lie opposite each other, better words about tipping; six more SolidCraft commands)"
---

## CamCraftLabs#1270 - Machinability 0.6.0

**Decided.** A minor step, because there is a new feature: **Show jaws** (CamCraftLabs#1085). The
section also has the two changes of the holding advice (CamCraftLabs#1201, CamCraftLabs#1202). The
section, dated 2026-12-24, is what `publish.py` publishes as the release notes.

The notes say that the drawn jaws are an aid to look at, and name what they do not check: the raw
stock, the vise under the jaws, the tool and its holder, the clamping force, and whether the part
bends, slips or tips. They say again that the advice names what to try and what to check, and is no
promise that the part will hold. One line names the known limits that are open at this release:
CamCraftLabs#1212, CamCraftLabs#1250, CamCraftLabs#1253, CamCraftLabs#1262, CamCraftLabs#1264 and
CamCraftLabs#1273.

CamCraftLabs#1273 has its own entry in the notes too, because it can make the picture show a hold that
the rating does not offer: **Show jaws** plans with the plugin settings, and the rating puts the intent
kept in the design on top of them. The entry on a refusal says that the button stops with an error,
and that the panel does not show the reason.

The update asks for approval again, for six more SolidCraft commands: `file.export`, `solid.box`,
`solid.combine`, `solid.move`, `solid.remove` and `appearance.assign`.

**Not as the fragment said.** The fragment of CamCraftLabs#1085 says that Moldability and Make
Parametric see the part alone. That is so on `main`, but not in their published versions, 0.3.8 and
0.2.0, which know nothing of the `Fixture: ` bodies. So the notes tell the user to undo the jaws before
they use these plugins, and also before a fix of this plugin (CamCraftLabs#1250).

**Dropped.** From the notes: the texts in more languages (CamCraftLabs#1106), because SolidCraft does
not tell a plugin the user's language and the panel stays English. The names of the data file and the
numbers of the pair rules, because the notes are for users. CamCraftLabs#1217 is not on `main` and
not in this release, so CamCraftLabs#1212 is a known limit. The three released fragments of the
plugin's `changelog.d/` are removed; the crates it is built from have none. The fragments of
Moldability and Make Parametric wait for their own releases.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main
first. `crates/machinability-plugin/tests/version.rs` holds the version and the newest changelog
section together.
