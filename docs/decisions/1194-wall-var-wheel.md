---
issue: 1194
summary: "a rim on both faces of a plate thinner than itself counts with its whole height in the length test of MOLD-WALL-VAR, so a wheel whose rim has thinner tips is found again; low rims on a thicker plate stay no wall"
---

## CamCraftLabs#1194 - the rim of a wheel is one wall through its web

**Decided.** CamCraftLabs#1183 lets a taper make a wall of a region only when the wall is at least as long as the region is thick, on the shorter of its two sides. Two things change in how that length is taken (`length` in `wall_var/rises.rs`):

- A side that ends at a plate counts with the whole height of the rim, the plate included, when the plate is thinner than the rim and the rim goes on past the other face of the plate. It goes on when it is there, a little past the plate (5 % of its thickness, `LIKE_SHARE`), at least as thick as the plate.
- On a round land the length is taken along the line between two of its mesh strips, when the taper leans that way. The least chord of such a land can be the width of one strip, which is a length round the wheel and not along the wall.

**Why.** The inner side of a wheel's rim ends at the web, so only the part of the rim on one face was counted. A rim 3 mm thick and 5 mm tall on a 2 mm web was taken for a low rim 1.5 mm high, and its right finding was lost ([second review of #1185](https://github.com/mkinney/CamCraftLabs/pull/1185#issuecomment-8025373413)).

**Dropped.** Taking the length test out: the low rim of CamCraftLabs#1183 gets its false finding back. Counting the whole height on a plate of any thickness: two low rims on a plate thicker than they are wide would then be a wall, and they are no more one than a single low rim is.

**Known limit.** A rim on one face only is judged by its own height, as before. So is a rim whose part on the other face is thinner than the plate, or no higher than 5 % of the rim's thickness.

**Cost to change.** Two functions, `past_a_plate` in `wall_var/rises.rs` and `way_of_taper` in `wall_var/skin.rs`. The tests are in `wall_var_wheel.rs`.
