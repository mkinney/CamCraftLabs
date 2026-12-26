---
issue: 1365
summary: "a foot ring of MOLD-WALL-VAR has a recess at least as wide as itself beside it and a tip square to its side, so channels with a groove along the base or with flush flanges keep their finding; the wall over the ring is also looked for three quarters of the way across, so a ring twice as wide as the wall gives none on any mesh"
---

## CamCraftLabs#1365 - a groove is no recess, and the end of a channel is no tip

**Decided.** The ask of CamCraftLabs#1284, whether a wall measure is the width of a low foot ring (`foot_ring::is_ring_measure`), has three changes:

- *The recess is at least as wide as the ring* (`is_groove`, in `ring_side` and `ring_column`). Where the air beside the land is narrower than the land, it is a groove in a thick floor, and the finding stays.
- *The tip is square to the way down* (`ring_side`), within the 14 degrees of `PARALLEL`. Near the end of a channel the least chord of its narrow floor slants through the corner, and the ray along it met the end face of the part as if it were the tip of a ring.
- *The wall over the ring is looked for in two places* (`RING_PLACES`): over the middle of the ring, and where no part is there, three quarters of the way across it from the recess. The middle of a ring twice as wide as the wall is on the inner face of the wall. On the flat strips of a mesh it can be in the air inside the cup, so the ring was not known. The rims of wheels are still read over their middle only.

**Why.** CamCraftLabs#1284 took a right finding from channels with a thick base, some of them at each pull, and a release with it would have been worse for them than Moldability 0.3.9. In 1680 checks of channels as STEP (12 with flush flanges, 72 with a groove; 5 turns in space, 4 pulls, 1 mm) 359 had lost the finding, and all have it again. In 540 checks of even cups with a ring 1.5 or 2 times as wide as the wall and 0.4 to 0.95 times as high as it is wide, 24 gave a false finding and none does now.

**What changes besides.** A foot ring twice as wide as the wall on a floor thicker than the wall: the finding stays, and its range now ends at the floor, or at the height of the ring with the floor, where it ended at the width of the ring. A ring exactly as high as it is wide (2 mm wall) gives none at 2 mm spacing now, as it did at 1 mm.

**What stays.** A groove as wide as the land beside it, or wider, makes two rails: that is the shape of an even channel on two foot rings, and it gives no finding by the width of the rails. Two rings under one cup, nearer to each other than they are wide, are no foot rings by this rule and can give a finding. With a thick floor near the least area share, one turn of a part can have the finding and another not, with or without this rule.

**Speed.** The one ray down to the tip is asked before the way up the wall, and a measure that both rules have is asked once. One run each of the 2915 checks of the sweeps on a shared computer: 609 s against 624 s before, and 524 s with the rule for foot rings off. The cups alone: 167, 191 and 118 s. The answers are the same with and without these two changes.

**Dropped.** *A limit on the depth of the groove*: the grooves that lost the finding are 0.33 to 0.66 of the base deep, as deep as the recess of a right ring. *The normals of the skins beside the side as the only way to the plate*, in place of the least chord with a square tip: not needed for any part here.

**Cost to change.** `foot_ring.rs`, `past_from` in `rises.rs`, and the two test files `wall_var_groove.rs`, of the mold crate and of the plugin.
