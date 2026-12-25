---
issue: 1228
summary: "The check-part differences measured on the mold test parts with the released 0.3.8, and where the missing 0.3.8 note is recorded"
---

## CamCraftLabs#1228 - The differences of check-part, measured on the released 0.3.8

**Decided.** The comparison of `check` with `check-part` on the mold test parts is measured on
the released `moldability-0.3.8.zip` with `solidcraft-cli` 0.68.0, and written down in
`docs/moldability-plugin.md` (section "check-part: the check another plugin calls"): 13 of the
17 parts give the same rules, severities and rating; `tray971_low` and `rounded_box_hole`
differ through the two reading routes' sample points; `cup966` and `fluted_cup` are refused by
`check-part` with a normal reply where `check` checks them. The fact that the 0.3.8 notes omit
`check-part`, though the 0.3.8 package carries it, is recorded in the plugin's changelog
fragment for the next release's notes ("Already in the 0.3.8 download, but not in its notes"),
the pattern the 0.3.8 notes used for what 0.3.7 shipped silently.

**Why.** CamCraftLabs#1233 implemented `check-part` and compared it with `check` before the
reply was shortened; it left `fluted_cup` uncompared and the comparison unrepeated, and its
release (0.3.8, cut from the commit that carries `check-part`) went out without a word of the
entry in its notes. A caller installs the released package, so the measurement belongs on it;
and the issue asks that every difference be written down, in the repository, not only in a pull
request body.

**Dropped.** Editing the published v0.3.8 release notes on `mkinney/solidcraft-moldability`:
publishing is the owner's step, and the release notes are the changelog section of the release
commit; the next release's note is the repository's own pattern for exactly this gap. Cutting a
0.3.9 release here: it would carry no code change, and a release is its own step. Re-running
the 178 MoldCraft test designs of the first comparison: they are another project's parts, and
the issue's Done means names the mold test parts, which are ours.

**Cost to change.** If a later measurement disagrees (a mold crate change moves a number), the
table in `docs/moldability-plugin.md` is edited with the run that shows it. If the next release
is cut before this fragment is read, the note simply lands one release later.
