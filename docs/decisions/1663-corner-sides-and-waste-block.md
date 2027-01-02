---
issue: 1663
summary: "MACH-SHARP-CORNER counts a corner only for a tool direction that a chosen setup uses, and MACH-WASTE measures its block about the axis that is vertical in the chosen setups, so more sides offered never make a part worse and a check from a side gives the share of the part really rotated so"
---

## CamCraftLabs#1663 - A corner counts for a side a setup uses; the waste block follows the side that is up

**Decided.** Two repairs to the machinability check, both about what the chosen setups mean.
A sharp inside corner (MACH-SHARP-CORNER) counts only for a tool direction that one of the chosen
setups uses (`src/corners.rs` takes the setups from its callers): an offered side that no setup
uses no longer turns a part worse. With no setup chosen, every offered direction counts, as
before. The waste block (MACH-WASTE, `src/checks/waste.rs`) is measured about the axis that is
vertical in the chosen setups: when every chosen direction lies along X (or Y), the plan is the
hull of the points seen along that axis and the height the part's extent along it; otherwise the
file's Z, as before. `kept`, `check` and the share of the text stay about the file's Z for the
callers that have no setups (`own_piece`, `other_ways`); the check of a part takes the axis from
the setups it chose.

**Why.** The issue gives two reproductions, both with the same setups planned either way. A block
of 80 x 60 x 50 mm with a slot in the top along X and a slot in the right side along Y rates easy
(98) with `+z,+x`, but with all six sides offered it rated costly (67 on `e0733433f`, impossible
(39) on `66b645f01` the issue was triaged at) with six MACH-SHARP-CORNER "along back": the corners
of the right slot run along Y, a direction no setup uses, and a tool from the back reached both of
their walls. More sides to choose from made the part worse. And the stored part `thin_tube`, turned
30 degrees about Z, did not rate as the part really rotated: checked from `+x` it measured its
block about the file's Z (no MACH-WASTE, 36 points), while the same part laid with its right side
up and checked from the top kept 14 % of its block (MACH-WASTE, 28 points). CamCraftLabs#1642
promises that "a side rates as the part really rotated" (`stand.rs`), and its changelog says a
check from one side gives the same verdict as the part really rotated so; for this tube it did
not. With the fix, the check from `+x` gives the same findings and the same score as the part
really rotated (28, MACH-WASTE 14 %), and the block with the two slots rates easy (98) with all
six sides, as with `+z,+x`.

**Dropped.** Taking the vertical axis from all offered directions, as `Stand::new` does, was not
chosen: the part stands as its chosen setups stand it, and when the offered sides are mixed but one
side makes the whole part, the block must be about that side. The two agree whenever the offered
directions are the chosen ones, which is the rotate search and a check named for one side.
Restricting `cut_from_a_side` (whether a tool from the side cuts a corner open) to the setups was
tried and dropped: `tests/open_corners.rs` (CamCraftLabs#1356) shows an offered side that no setup
uses still cuts a corner that is open from the side, and the machine can come from any side it is
offered, so that check keeps every offered direction. Keeping the old behaviour and special-casing
the tube was not chosen: the issue is about the rule, not the part.

**Cost to change.** The corner rule reads the setups at two calls (`analysis.rs`, `look.rs`) and
one helper (`chosen`); a later change to what counts touches those and the two tests added here
(`tests/rotate_slots.rs`, `tests/rotation.rs`). The waste axis is one function (`up_axis`) over one
parameter (`block_up`); moving it to all offered directions, or to the part's own frame, changes
that function and the test `the_waste_block_follows_the_side_that_is_up`.
