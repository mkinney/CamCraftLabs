---
issue: 1253
summary: "The width of a pocket or slot is measured across the pocket's own plane walls, from the walls on both sides of the probe, and the narrower span counts; round floors keep the chord along the sides of the part"
---

## CamCraftLabs#1253 - A pocket width measured across the pocket's own walls

**Decided.** `walls::across` still starts along the two sides of the part (CamCraftLabs#1212). Each
of the two walls that such a line hits then gives a direction of its own, when it is a `"plane"`
face: its normal, projected square to the floor. The narrower of these spans is the width. The
starting span stands when no wall hit is a plane, and it takes part when each plane wall hit is
shorter than half of it. Both callers follow: `pocket_floors` and `slotfix::widen`.

**Why.** A pocket or slot turned in its plate looked wider than it is, and a narrow one could be
missed, because MACH-DEEP-NARROW, MACH-SLOT-DEPTH and MACH-SMALL-FEATURE use the width.
- *Both walls:* the first version asked only the wall on one side. In a slot that opens into a
  pocket the ray leaves through the open end and hits a wall across the slot's length: a 3 mm slot
  read 10 mm and lost its three findings. With one flat and one curved wall the answer depended on
  which of the two the ray hit.
- *Plane walls only:* an earlier version followed every wall and changed three stored answers on
  round floors (`thick-permanent.halves` 10.75 to 18.75, `thick-zamak.halves` 4.5 to 12.5,
  `pin_blind_counterbore` 79.6 to 80.0). There the chord at the probe is the local width.
- *Short walls:* the normal of a tooth on a wall is not the direction across the slot. With small
  teeth on both walls a slot along its plate read 4.9 mm in place of 3.4 and lost
  MACH-DEEP-NARROW. The half is our own choice, not a value from a source.

All 181 stored `data/**/*.brep.json` parts give the same analysis as before, byte for byte.

**Dropped.** Letting the starting span take part in every case: a chord over the corner of a turned
pocket is too narrow (4.4 mm in a 6 mm square turned 45 degrees). A diameter for round floors: more
machinery for no stored answer.

**Known limit.** Where no plane wall gives the direction across (two curved walls, or teeth on
both), the width still follows the turn, as it did before.

**Cost to change.** Contained in `walls::across` and `walls::follow`. The tests are
`crates/machinability/tests/turned_pockets.rs` and `turned_open_slots.rs`.
