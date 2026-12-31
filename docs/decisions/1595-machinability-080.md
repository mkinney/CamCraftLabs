---
issue: 1595
summary: "Machinability 0.8.0 (one answer and one step at a time, the open inside corner is found, Make it for a part at an angle, soft jaws; SolidCraft 0.77.0 or newer; component.list in place of file.export)"
---

## CamCraftLabs#1595 - Machinability 0.8.0

**Decided.** A minor step by the rule of [CamCraftLabs#708](708-plugin-versions.md), because there are
new features: the answer on top and the tab **Fix** (CamCraftLabs#1386), the list and the report page
(CamCraftLabs#1415), the workspace (CamCraftLabs#1498) and the drawn soft jaws (CamCraftLabs#1294). The
section, dated 2026-12-30, is made of the plugin's waiting entries and is what `publish.py` publishes as
the release notes.

The minimum SolidCraft goes from 0.60.2 to 0.77.0, the one that the plugin is tested with
(CamCraftLabs#1338, CamCraftLabs#1581). The notes say so first. The plugin asks for `component.list` and no
longer for `file.export` (CamCraftLabs#1446), so SolidCraft asks for the approval again.

**What a user can take for a fault.** The notes say it in plain words:

- An L outline or a part with crossed ribs can go from 100 to 39 points, because its sharp inside corner is
  now found (CamCraftLabs#1356). With the tool from all six sides, such a part gets the finding only when it
  lies at an angle: the sides are those of the design, as in 0.7.0.
- The page **Make it** stops for parts that got steps from 0.7.0. On the stored parts the reason is each
  time that the steps could not be done as written: soft jaws with too little to hold, a thin end mill
  that would have to cut too deep, or a narrow place that no end mill of the page gets into.

**What this version can miss.** A hole in a corner cut that is nearly as large as the sides of the plate, or
in a side of a point beside very short side walls, no longer gets its note on an odd angle. The outline cannot
tell such a plate from a gusset ([CamCraftLabs#1255](1255-frame-axis-and-square-holes.md),
[CamCraftLabs#1367](1367-odd-angle-sides.md)). The notes name it with the known limits.

The hint that the jaws can crush the part speaks less often than in 0.7.0, where one line of sight to a cut wall
was enough: now at least half of the lines that meet a wall must first meet a cut one. A part just under half
gets no hint until a later setup cuts more ([CamCraftLabs#1290](1290-crush-and-thick-stock.md)). The notes say so,
with this limit.

The line "measure beside the slots" of **Make it** is only for a round part that stands upright in the drawing,
and the full diameter is not given with three wide hollows or a slot opposite a flat (CamCraftLabs#1357,
CamCraftLabs#1395). The notes name both with the known limits.

**Translations.** The notes and the public README each have one line: every language but English is a machine
translation that no native speaker has reviewed, the safety lines included. The catalogs say the same in their
`_note` ([CamCraftLabs#1106](1106-machinability-languages.md)). The setting **Language** (CamCraftLabs#1504) is
new in this version, and the release does not announce it or list the languages.

**Left out of the notes.** The setting **Language** and the entries of CamCraftLabs#1106, except for the line
above; names of data files and reply fields; and faults that came and went since 0.7.0.

The entries of the `machinability` crate stay in its own `changelog.d/`, as they did for 0.7.0. What a user of
the plugin sees of them (the walls of a deep slot, CamCraftLabs#1563, and the names of materials,
CamCraftLabs#1503) is in the notes.

**The public README** names the tabs and the buttons as they are now. Its pictures stay.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
`crates/machinability-plugin/tests/version.rs` holds the version and the newest changelog section together.

**Not done here.** The trial with two designs in SolidCraft's window: the job that prepared this could start
neither SolidCraft nor a hidden screen. It is the first box of CamCraftLabs#1595.
