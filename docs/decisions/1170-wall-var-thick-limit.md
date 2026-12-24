---
issue: 1170
summary: "MOLD-WALL-VAR leaves a wall out as a thick section only above the limit that MOLD-THICK uses, so that no wall is too thick for the one rule and too thin for the other"
---

## CamCraftLabs#1170 - a wall that halves over a taper

**Decided.** The limit above which a section is thick (`walls::thick_limit`) is never under the one of
`MOLD-THICK`: it takes the larger of the nominal wall it is asked with and the median of all wall
measures. Only `MOLD-WALL-VAR` asks with another nominal wall, so only that rule changes. Its nominal
wall stays as `1068-rim-ledge-and-taper.md` decided.

**Why.** `MOLD-WALL-VAR` leaves out the sections that `MOLD-THICK` reports. Since CamCraftLabs#1068 its
nominal wall leaves out the measures of a taper (commit 1a49ec17), and the limit went down with it. On a
disc from 6 to 3 mm the nominal wall became 3 mm and the limit 5.5 mm at 1 mm samples, while the median of
all measures, with the taper, is higher, and so is the limit of `MOLD-THICK`. The 6 mm middle was in
neither rule.

**Compared** with `main` at ed32780e, release build, pp and abs, the measured value of every finding of
every rule:

- The 177 stored parts of `data` at 2, 1 and 0.5 mm, 1,062 runs: nothing changes.
- 1,042 discs, tubes, plates, rimmed boxes and beaded cups at 2 and 1 mm, 4,168 runs: 224 runs that had no
  `MOLD-WALL-VAR` have one, none loses it, 10 runs on tubes read 6.01 mm for 6.00 mm, and no other rule
  changes. The 432 runs on boxes and cups, the shapes of the false findings that CamCraftLabs#1068
  removed, do not change.
- 75 discs from 4 to 2 mm at 3.1, 3.3 and 3.6 : 1, pp, 1 mm: 42 have no thickness finding on `main`, 8 now.

**Limit.** Those 8 discs, and 24 of the 4,168 runs, had a finding in 0.3.6 and have none here. The thin
ring outside the taper is narrower than the nominal wall and at most 1.5 times as wide as it is high, so
it counts as a rim: the rule of CamCraftLabs#1068, not the limit. This change leaves that rule alone.

**Dropped.** The limit from the median of all measures alone: where that median is the lower one, it could
take walls out of the rule that are in it now.

**Cost to change.** One line in `walls::thick_limit`.
