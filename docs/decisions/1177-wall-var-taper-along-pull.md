---
issue: 1177
summary: "the part may be more than 1.5 times as thick across the ball beside a wall region as the region is when a taper, whichever way the pull is, leads up to the region from a thinner wall"
---

## CamCraftLabs#1177 - a thick edge behind a taper keeps its finding with the pull along it

**Decided.** The earlier measure of `MOLD-WALL-VAR` (`solid::is_wall_earlier`) keeps the upper limit of CamCraftLabs#1063 on the section through the ball beside a region: at most 1.5 times the region's thickness (`END_SECTION`). One case may pass it: a taper leads up to the region (`taper::rises_to`). From one of the two skins of the region, a run of skins that lean against that skin comes to a skin that carries a wall to the same skin across, more than 10 % (`LIKE_MOST`) thinner than the region. The lean is against the skin of the region, not against the pull.

**Why.** The limit keeps the width of a low rim out. Under a taper the plate runs on across the ball too, so the limit also refused the thick edge behind it. With the pull across the wall, `led_to_the_end` and the added measure of CamCraftLabs#1053 find that edge, but both look for a taper that leans against the pull (`Skins::is_sloped`). On a wall that stands along the pull with the edge along it, the taper runs along the pull and nothing was left to speak for the edge: a 2 mm wall with a 2.8 mm edge 1.4 mm wide behind a 2:1 taper lost its right finding at 2 and 1 mm ([review of #1063](https://github.com/mkinney/CamCraftLabs/pull/1063#issuecomment-8019923723)).

**Dropped.** Removing the limit: it keeps the width of a low rim from being a wall. Making `Skins::is_sloped` itself free of the pull: the rims, the ledges and the added measure all use it, so it would change answers far from this fault.

**Known limit.** The added measure and the exception to the 5 % share still need a taper that leans against the pull. The very narrow edge of CamCraftLabs#1053 is still missed with the pull along it, as it was before CamCraftLabs#1063.

**Cost to change.** One function in `wall_var/taper.rs` and one in `wall_var/skin.rs`. The tests are in `wall_var_pull.rs`.
