---
issue: 1183
summary: "a taper lets a wall region pass the 1.5 times limit of MOLD-WALL-VAR also when it is on both sides of the wall, but not when the wall with its taper is shorter than the region is thick: that is a low rim with a thinner tip"
---

## CamCraftLabs#1183 - a low rim with a thinner tip is no wall, and a taper may be on both sides

**Decided.** CamCraftLabs#1177 lets a region of `MOLD-WALL-VAR` pass the limit on the section through the ball beside it (`END_SECTION`) when a taper leads up to it from a thinner wall. Two things change in that test, now in `wall_var/rises.rs`:

- The wall must be at least as long as the region is thick, measured across the land from the far end of the region to the far end of the thinner wall, on the shorter of its two sides. A shorter one is a low rim, and its width is no wall.
- The taper may be on both sides. The thinner wall is looked for between the skins that the tapers on the two sides lead to, not only on the same skin across.

**Why.** A rim with a foot 2 mm wide, 0.9 mm high in all, and a tip 1.5 mm wide has a taper between two widths of its own. The test took the tip for the thinner wall and gave 33.5 % (2.00 to 3.00 mm) on a 3 mm ring ([review of #1179](https://github.com/mkinney/CamCraftLabs/pull/1179#issuecomment-8023268683)). A wall that widens evenly on both sides never has one skin across from both its thin and its thick part, so a gentle taper of that kind still lost its finding.

**Dropped.** Asking that the part ends past the region: a wall with a thick foot on a base, or a thick band in the middle of a wall, would then lose its finding. Comparing the height of the tip alone with its width: a tip can be higher than it is wide on a rim that is lower than it is wide.

**Known limit.** A rim at least as high as its foot is wide still counts as a wall. So does the width of some low rims that the ball fills by itself, as before CamCraftLabs#1177. The length is taken at one measure of the region, the one nearest to its middle.

**Cost to change.** One file, `wall_var/rises.rs`. The tests are in `wall_var_rim_tip.rs` and `wall_var_pull.rs`.
