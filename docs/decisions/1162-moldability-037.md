---
issue: 1162
summary: "Moldability 0.3.7 (patch: the default parting plane goes up in more cases, edges judged from the exact surfaces, fewer false wall findings, no new SolidCraft permission)"
---

## CamCraftLabs#1162 - Moldability 0.3.7

**Decided.** A patch step: no new check and no changed limit since 0.3.6. The default parting plane
(CamCraftLabs#1071, CamCraftLabs#1097), the sharp-edge and rounding reading (CamCraftLabs#1064,
CamCraftLabs#1078, CamCraftLabs#1081), MOLD-WALL-VAR (CamCraftLabs#1068, CamCraftLabs#1099,
CamCraftLabs#1100) and MOLD-WALL-UNIFORM (CamCraftLabs#1060, CamCraftLabs#1061, CamCraftLabs#1062,
CamCraftLabs#1098) changed. The new section, dated 2026-12-23, is what `publish.py` publishes as the
release notes. Its numbers come from the plugin's own check of the same STEP files at the 0.3.6 commit
and at this one; those on bushings, round posts, tapered tubes, the tray, the discs and the plate are
from the reviews of the pull request, on the reviewers' own parts.

The notes also name what a user can take for a step back:
- a wall step that is over the limit at only some copies is now one row per copy (CamCraftLabs#1163),
  and a tapered round tube near the 3 : 1 limit can get more wall step rows,
- a tapered round tube can get a new, correct sharp-edge row at the crease of cone and cylinder, and a
  lower score; an inside rounding that is too small can get a row for each rounded corner patch.

And three faults that this release has and does not fix:
- the default parting plane is still not raised on some round parts with a straight hole or a shallow
  recess in the bottom, so the false MOLD-UNDERCUT stays; the notes keep the advice of 0.3.6 to type
  the height (CamCraftLabs#1173),
- some round posts with tangent rounded ends still get the false MOLD-STRIP, and no MOLD-DRAFT
  (CamCraftLabs#1169),
- some parts whose wall halves over a short taper lose their right MOLD-WALL-VAR finding: seen on round
  discs and tubes at 3.1 to 3.8 : 1, and on a plate with a 1 : 1 ramp (CamCraftLabs#1170).

**Dropped.** From the notes: the coarse face tolerance and the flat-bottom tolerance of
CamCraftLabs#1071 and CamCraftLabs#1097, because the plugin's STEP reader gives every face a tolerance
of 0 (as in CamCraftLabs#1072); the steep hook one mesh row high and the small creases into freeform
faces, which were not seen in the plugin's own check; the text catalog of CamCraftLabs#1107 and the
text ids of CamCraftLabs#711, because the panel and the findings look the same. The two released
fragments of the plugin's `changelog.d/` are removed; the mold crate's fragments stay for its fold-in.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so the version changes on main first.
