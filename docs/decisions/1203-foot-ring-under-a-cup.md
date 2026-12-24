---
issue: 1203
summary: "in the length test of MOLD-WALL-VAR a rim counts through its plate only when it goes on as the same wall (at most 10 % thinner) or as a short half (at most 1.5 times as high as thick), measured above a fillet at the plate, so a low foot ring under a cup is no wall"
---

## CamCraftLabs#1203 - a foot ring under a cup is not the rim of a wheel

**Decided.** This narrows CamCraftLabs#1194, where a rim counts with its whole height, the plate included, when it goes on past a plate thinner than itself. Until now it was enough that the part past the plate is as thick as the plate. Now that part must be one of two things (`past_a_plate` in `wall_var/rises.rs`):

- the same wall: at most 10 % thinner than the rim (`LIKE_MOST`, the step inside which the rule takes two measures for one wall);
- a short half: at least as thick as the plate, as before, and at most 1.5 times as high as it is thick (`END_SECTION`, the limit that the rule already has for a short thick end).

The part past the plate is followed up along its middle to its end, in steps of 5 % of the rim's thickness and over at most twice that thickness. The thickness for the 10 % is taken half way up, that for the 1.5 times a quarter of the way up, and neither higher than the rim is thick.

The plate is looked for half way to a rib that stands nearer to the rim than the rim is thick, and not inside that rib.

**Why.** Over the foot ring of a cup, past the floor, stands the wall of the cup. It is as thick as the floor, so the height of the cup was taken for the height of the ring, and the width of a ring 1 mm high was reported as a wall ([first late review of CamCraftLabs#1196](https://github.com/mkinney/CamCraftLabs/pull/1196#issuecomment-8029457691)). With a wall and a floor of one thickness the answer turned on a few microns of the mesh ([second late review](https://github.com/mkinney/CamCraftLabs/pull/1196#issuecomment-8030445767)). At the new limit of 10 % the wall of the cup, which is reported by itself, is within 10 % of the ring, so the range that is reported hardly changes there.

A cup has a fillet between its floor and its wall. Just past the floor the fillet makes the part about as wide as the ring, and a line up from the middle of the ring leaves the part through the fillet, so one measure there took a tall wall for the same wall or for a short half ([reviews of CamCraftLabs#1207](https://github.com/mkinney/CamCraftLabs/pull/1207#issuecomment-8032677084)).

**Dropped.** One measure right past the plate: it is inside the fillet. The thickness half way up for the 1.5 times too: it loses rims whose thinner half slopes to its tip. The 10 % alone, the direction of both reviews: in our sweep it loses 37 of 1,888 findings on wheels whose rim is thinner on one face, and 49 more get a smaller range. Taking the rule of CamCraftLabs#1194 out: the wheel of that issue loses its finding again.

**Known limits.**
- *A right finding missed.* A rim whose other half is more than 10 % thinner and more than 1.5 times as high as thick looks like a cup on its foot ring, and is judged like one: the thinner half is reported and not the thicker one. When the thinner half is within the limit of the material, the finding goes: with abs (25 %) a web of 2.5 mm with a rim of 3.25 mm on one face and 2.8 mm on the other gives none, with pp mostly 2.24 to 2.81 mm. It can also go where the thinner half is not found at all.
- *A false finding left.* A shallow tray, whose wall stands at most 1.5 times as high over the floor as it is thick, has the shape of a rim with a thinner half. The width of its low foot ring is then reported, as since CamCraftLabs#1194: floor 2 mm, wall 2.1 mm, 4 mm tall, ring 3 mm wide gives 2.00 to 3.00 mm. With a second ring close beside the first, the plate is now found between the two, and the tray gives the same finding, which it did not before this change. No measure of ours tells this tray from a wheel whose rim is as uneven, and to leave out the short half would lose right findings on such wheels.
- On a round part the mesh makes the 1.5 inexact by a fraction of a percent.

**Cost to change.** One function, `past_a_plate`. The tests are in `wall_var_foot_ring.rs` and `wall_var_wheel.rs`.
