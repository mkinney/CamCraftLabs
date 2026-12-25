---
issue: 1224
summary: "The 0.3.8 notes after the audit of the release PR: the check-part entry is in the section, the foot ring example has its full size, the wheel rim entry is out"
---

## CamCraftLabs#1224 - the 0.3.8 notes after the audit of the release PR

**Decided.** Three texts of the 0.3.8 section changed, no check did:
- The `check-part` entry (CamCraftLabs#1228) is the first bullet of the section, and the waiting
  fragment `changelog.d/1228-check-part.md` is deleted. Its commit merged into main before the
  release merge commit, so the 0.3.8 download holds it; the waiting fragment would have the next
  release announce it as new. The release decision file now names the three fields in which the
  built `plugin.json` differs from the published v0.3.7 zip: `version`, the entry `check-part` and
  the command `model.mesh`.
- The foot ring example has the full size of the ring: under the wall of a tray of 30 mm radius,
  2 mm floor, 2.1 mm wall and 4 mm height without the ring, a ring as the ring of the cup of
  CamCraftLabs#1203 is, 3 mm wide at the floor, 1.2 mm high and 2.3 mm at its tip. That tray had
  no main walls finding in 0.3.7 and has main walls from 2.00 to 3.20 mm in 0.3.8, at three pulls,
  checked with the plugin's own STEP reader and check at 58a2260a and on this branch.
- The wheel rim entry (CamCraftLabs#1183, CamCraftLabs#1194) is out of the notes.

**Why.** The audit of the release PR (CamCraftLabs#1232) found the waiting fragment, the example
without its ring height and bevel, and a wheel improvement that two independent reviewers could
not reproduce. The sweeps here confirm it: 241 parts made in SolidCraft (181 trays, 51 wheels, 2
taper plates, 6 discs, 1 bushing), 723 runs of the plugin's check at 58a2260a and on this branch,
each part at three pulls. No wheel changed, on rims of one face or of both, tips from 0.75 to
2.85 mm, sloped or square sides: the #1194 fix reverts the #1185 regression, and #1185 was never
in a release, so 0.3.7 already found the full rim; the entry promised a change no user can see.
The #1183 taper on both sides did not show on the two taper plates built for it either. The
controls show the comparison is sound: the bushing of #1173 loses its false undercut and the six
discs of #1170 get their main walls finding back, both exactly as the notes say. The tray example
is the one the audit asked for: with the ring 1.2 mm high and its sides stepped and sloped as the
cup ring of #1203 is, the tray of the notes reproduces the numbers CamCraftLabs#1230 recorded
("none in v0.3.7, now 2.00 to 3.20 mm"). A square ring, a 0.3 mm bevel on its tip, or a straight
conical side instead of the stepped ones do not show the fault, which is why the first text could
not be rebuilt from itself.

**Dropped.** Keeping the wheel entry with another example: no wheel part showed a difference, in
51 variants. The 0.3 mm bevel of the first review as the example: it does not reproduce the
fault, on the tray of the notes or on any of the 181 trays. An "already in the download" entry for
#1183 and #1194: the notes name what a user can see, and these two show nothing.

**Cost to change.** If a wheel or a two-sided taper part is found that really changes between
0.3.7 and 0.3.8, the entry can come back in a later release's notes; the sweep numbers are in the
PR of this file.
