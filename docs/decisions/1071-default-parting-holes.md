---
issue: 1071
summary: "mold check: the default parting plane rises over a lower-edge rounding whenever every other held face lies above the new plane or is freed by it, and the move holds nothing new (side hole in drafted walls, straight through hole, shallow recess in the bottom); a face tolerance counts up to 0.0001 mm at the plane; a row of curved-face triangles that leans over 11.5 degrees is a hook by itself"
---

## CamCraftLabs#1071 - the default parting with holes, a coarse tolerance, a one-row hook

**Decided.**

- **What stops the raise is what the raise would harm.** #971 raised the default plane only when
  nothing but the rounding was under the first vertical wall. A part with drafted walls has no such
  wall, and a through hole has one at the bottom, so both kept a false undercut on the rounding. Now
  the plane goes to the top of the rounding when
  - every other held face lies whole above the new plane, where its way out is the same as before,
    so the check still reports it (a side hole), and it does not touch the rounding (a wall that
    opens upward from the rounding hooks itself, as in #971);
  - or the new plane frees that face whole: the walls and the floor of a recess in the bottom that
    is no deeper than the rounding is high, also with sloped sides;
  - and, when there is such a face or a vertical wall starts under the new plane, no sample that was
    free at the lowest point is held at the new plane. A straight through hole passes. A hole that
    opens upward does not: the plane would hold its lower end.

  A rounding that the file cuts into faces one above the other counts as one, also when the wall of
  a hole starts lower than its upper slices: a slice belongs to the rounding when it is nowhere
  flatter than the end of the slice below it (within 3 degrees, `CARRY` in `parting.rs`, our own
  choice). A side that flares out again over the rounding is no slice, and is reported as before.
- **A face tolerance counts up to 0.0001 mm at the parting plane.** A file can give 0.1 mm, and then
  an R0.4 edge at the plane was not reported at all. At this bound it reads 2.03 % for every
  tolerance, against 2.04 % with an exact face.
- **A steep row of a curved face is a hook by itself.** On a hook one mesh row high the mean of
  the corner normals cancels the lean. A triangle that leans more than 0.2 (11.5 degrees) against
  the way out now counts without them, when the triangles beside it lean with it (at most one that
  shares an edge with it leans the other way: the next row). A mesh that twists between two rings
  of a drafted wall has triangles as steep, but both their neighbours lean the other way. A cone
  and a cylinder have straight sides and never count this way. The limit is our own choice. With 0.1 the keychain, a part
  that was really molded, gets two false undercuts; with 0.15 and 0.2 no stored part changes.

**Measured** against `main` at 21526c6e: each stored part along six pulls, and 101 meshed parts.

| Case | `main` | Now |
|---|---|---|
| Straight through hole, R1 to R3, walls of 0 to 5 degrees (15 blocks) | 15 with a false undercut | 0 |
| R0.4 edge at the plane, face tolerance 0.001 / 0.01 / 0.1 / 1 mm | 1.98 % / 1.00 % / none / none | 2.03 % each |
| Rows 0.3 mm high at 14 and 17 degrees, one leaning out | none | 0.45 % and 0.56 % |

On the stored parts each undercut or strip finding that is gone is on a rounding or chamfer below
the raised plane, which the mold now leaves downward. No side hole or other hook is lost.

**Limits.** A one-row hook that leans less than 11.5 degrees still reads as mesh noise, and a row
lower than the sample spacing can fall between the samples ([mold.md](../mold.md)). A coarse mesh of
several low rows, each turned against the next, can still read as held on a drafted wall, as before
this change. A face is
reported only when more than 2 % of its samples are held (`HELD_SHARE` in `undercut.rs`, not changed
here), so one hooked row on a tall face of many rows gives no finding. A through hole
that is straight at the bottom and then opens upward under the top of the rounding keeps the lowest
plane and the finding on the rounding: one flat plane cannot free both. The same holds for a recess in
the bottom that is deeper than the rounding is high: the roundings are reported next to it. One that opens upward from
the bottom is as after #971: the plane rises and the hole's lower end is reported.

**Dropped.** Only telling the user to move the parting line up: the check can test the move itself.
A bound of 0.001 mm on the tolerance: the R0.4 edge then reads 1.98 % and falls under the 2 % strip
limit of PP, a milder finding than the exact face gives.

**Cost to change.** The raise is `default` in `crates/mold/src/parting.rs`; the two bounds are one
constant each (`PLANE_MOST` in `undercut.rs`, `STEEP` in `release.rs`).
