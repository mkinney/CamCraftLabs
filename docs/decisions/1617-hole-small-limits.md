---
issue: 1617
summary: "machinability MACH-HOLE-SMALL: nothing down to 2.5 mm, a note under 2.5 mm, costly under 1 mm, whatever the depth and the material; `min_drill` is 2.5 mm (was 3); our own limits, with Bralla's 3 mm beside them"
---

## CamCraftLabs#1617 - the limits of MACH-HOLE-SMALL

**Decided.** The limits of [this comment on CamCraftLabs#1617](https://github.com/mkinney/CamCraftLabs/issues/1617#issuecomment-8248344729): no finding down to 2.5 mm, a note from 2.5 to 1 mm, costly below 1 mm. They replace items 1 and 2 of [637-hole-small.md](637-hole-small.md) as follows:

1. The default of `min_drill` is 2.5 mm (was 3). The diameter of the smallest tool is still the limit when it is smaller, and 0 still turns the rule off.
2. The size alone makes the hole costly, under 1 mm. A deep hole or a tough material no longer does: the comment names sizes only, a deep hole has MACH-HOLE-DEEP, and the material has its own factor.

**Why.** The comment gives the reason: experience with a real part. The source of the rule still fits: Bralla (2nd ed., p. 4.50) calls about 3 mm a convenient lower limit for production. The rule cites it for that and for drills that break, says that 2.5 and 1 mm are our own, and its first fix names both sizes.

**Not changed.** The advice to add a hole, for a pressed-in pin or for a screw into a separate block, keeps the 3 mm of the source: a hole that the design has may be small, one that we propose need not be. With 2.5 mm a wall 5 mm thin would get the advice to screw it on.

**Dropped.** A second setting for the 1 mm limit: nobody asked for one. A costly finding for a small hole that is also deep: it said the same as MACH-HOLE-DEEP, and the hole paid twice.

**Cost to change.** `settings::DEFAULT_MIN_DRILL`, `COSTLY` and `PRODUCTION` in `hole_small.rs`, the first fix of the rule in 24 languages.
