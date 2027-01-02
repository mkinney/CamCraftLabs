---
issue: 1595
summary: "Machinability 0.8.0 (one answer and one step at a time, more corners and thin walls are found, small holes and countersinks are no false alarms, the other sides, soft jaws, fixes in inch designs; SolidCraft 0.78.0 or newer; component.list and solid.convert_blend in place of file.export and timeline.redefine)"
---

## CamCraftLabs#1595 - Machinability 0.8.0

**Decided.** A minor step by the rule of [CamCraftLabs#708](708-plugin-versions.md), because there are
new features: the answer on top and the tab **Fix** (CamCraftLabs#1386), the list and the report page
(CamCraftLabs#1415), the workspace (CamCraftLabs#1498), the drawn soft jaws (CamCraftLabs#1294) and **Try
the other sides** (CamCraftLabs#1642). The section, dated 2027-01-01, is made of the plugin's waiting entries
and is what `publish.py` publishes as the release notes.

The minimum SolidCraft goes from 0.60.2 to 0.78.0, the one that the plugin is tested with
(`tools/solidcraft-cli/pin.env`; CamCraftLabs#1338, CamCraftLabs#1605). The notes say so first.

**What it asks for.** 22 SolidCraft commands, as before. New are `component.list` (CamCraftLabs#1446) and
`solid.convert_blend` (CamCraftLabs#1669); `file.export` and `timeline.redefine` are gone. So SolidCraft asks for
the approval again. The command group `file`, the folder, the clock, the data in the design and 512 MiB of memory
are as in 0.7.0.

**The order of the notes.** The places where the plugin can miss something, so that a wrong part can come of it,
stand right after the minimum SolidCraft and before what is new. Limits that only show a problem that is none, cost
time or look wrong stand at the end. The first list has:

- a hole, a slot or a pocket that is moved inside the part after the check: the panel does not see it, and the old
  answer stays, "Ready to make" too (CamCraftLabs#1733). It is the first of the list, with what to do: press **Check
  part** after each change. 0.7.0 has the same limit, but it had no "Ready to make" on top;
- a face that the STEP reader leaves out without a word (CamCraftLabs#1656, as in 0.7.0);
- a thin wall beside a countersink in a sloping face, where a leaning hole rises to a step, or at the round
  corner of a pocket, and the sharp lip at a pointed cone from the far side (CamCraftLabs#1698, CamCraftLabs#1664, [CamCraftLabs#1618](1618-not-measured.md));
- a countersink at an odd angle whose cone is wider than 12.7 mm (`MAX_CHAMFER_WIDTH` in
  `crates/machinability/src/edgegeo.rs`; CamCraftLabs#1619);
- the hint that the jaws can crush the part, which speaks less often than in 0.7.0
  ([CamCraftLabs#1290](1290-crush-and-thick-stock.md));
- **Try the other sides**, which can say "can be made" for a hole that was not judged from that side
  (CamCraftLabs#1710);
- a slot with a bend or a branch at an angle (CamCraftLabs#1311, CamCraftLabs#1379), where to measure a round part
  (CamCraftLabs#1357, CamCraftLabs#1395), a vise grip on a small area (CamCraftLabs#1262), and a joint that a fix
  breaks (CamCraftLabs#1726).

The list is not complete, and the public README says "the most important places". Left out is a round in a narrow
notch that is drawn in a few flats (CamCraftLabs#1674).

**What a user can take for a fault.** The notes say it in plain words:

- A part with a sharp inside corner that is open on two sides (CamCraftLabs#1356) or beside a round wall
  ([CamCraftLabs#1635](1635-corners.md)) can go from 100 to 39 points, because 0.7.0 missed the corner. With the tool
  from all six sides, an L outline gets the finding only when it lies at an angle: the sides are those of the design.
- The page **Make it** stops for parts that got steps from 0.7.0, because the steps could not be done as written:
  soft jaws with too little to hold, a thin end mill that would have to cut too deep, or a narrow place that no end
  mill of the page gets into.
- A hole of 1 to 2.5 mm is a note, whatever its depth and material
  ([CamCraftLabs#1617](1617-hole-small-limits.md)). In titanium, stainless steel or a nickel alloy, or when it was deep,
  0.7.0 called it costly.
- A part that stands higher than the Z travel "cannot be made" that way up, where 0.7.0 called it costly
  (CamCraftLabs#1642).
- Some files with a damaged edge are refused now ([CamCraftLabs#1630](1630-unread-face.md)).

**Two designs.** The window trial of the state before CamCraftLabs#1598
([comment](https://github.com/mkinney/CamCraftLabs/issues/1595#issuecomment-8240252744)) found that the fix buttons of
a design still worked when another one had been checked after it. CamCraftLabs#1598 repaired that, and a second trial
saw the repair ([comment](https://github.com/mkinney/CamCraftLabs/issues/1595#issuecomment-8244830091)). Of the three
points which that trial found, one part is repaired: **Save the log to a file** no longer ends the check of the other
design (CamCraftLabs#1602). The other points are still so in the code, and the notes name them: the red box after a
click on the line of an unchecked design, **Confirm threads** and **Show jaws** that end the other check, and no line
before the check with its material and settings.

**Compared with 0.7.0** (352590e89) at cb4af878, default settings, tool from the top and from six sides, 874 runs.

- All 437 stored STEP files. 0.7.0 refused 4 of them, now none is refused. Of the 433 others, 361 have the same findings
  and score from the top and 369 from six sides. Each other difference has a reason in the text of the pull request.
  One face that the tool cannot reach is new, and true: on `pin-draft-2.halves` from six sides, where the lower half
  has only a narrower cone under a hole of D5.6. No stored part has a hole that was not judged
  or a wall that was not measured.
- **Make it**: 18 stored parts that got steps get none, for the reasons above, and 3 get steps that had none.
- 20 ordinary parts at 0, 17 and 45 degrees. The set of the first comparison was not stored, so the parts were
  made again, with the same names but not the same sizes. 18 of the 20 have the same findings and score. The L
  outline gets its corner (from six sides only at 17 and 45 degrees), and the hexagon with a side hole loses a false
  note on an odd angle.

**Translations.** The notes and the public README each have one line: every language but English is a machine
translation that no native speaker has reviewed, the safety lines included, and where the setting is. The catalogs say
the same in their `_note` ([CamCraftLabs#1106](1106-machinability-languages.md)), and the setting marks each language
([CamCraftLabs#1633](1633-machine-translation-notice.md)). The release does not announce the setting or list the
languages. No owner decision on this was found.

**Left out of the notes.** The setting **Language** and the entries of CamCraftLabs#1106, except for the line
above; names of data files; faults that came and went since 0.7.0; and the guide's answer for two ratings that save
their settings at the same moment (CamCraftLabs#1631).

The entries of the `machinability` crate stay in its own `changelog.d/`, as they did for 0.7.0. What a user of
the plugin sees of them (the walls of a deep slot, CamCraftLabs#1563, the names of materials, CamCraftLabs#1503,
cones in two halves, CamCraftLabs#1637, and a part higher than the Z travel, CamCraftLabs#1642) is in the notes.

**The public README and the store page** name the tabs and the buttons as they are now. Their pictures stay.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
`crates/machinability-plugin/tests/version.rs` holds the version and the newest changelog section together.

**Not done here.** The trial of this version's own plugin file in SolidCraft's window. The two trials above used files
of `main` from before this merge, which still said 0.7.0.
