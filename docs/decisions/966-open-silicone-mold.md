---
issue: 966
summary: "a silicone mold refuses a cavity whose core a split would leave loose, and --open-mold makes a one-piece mold, open at the part's flat base, with the core joined to the block"
---

## CamCraftLabs#966 - A silicone mold for a cup gets a loose core when the mouth is on the parting plane; add a one-piece open mold

**Decided.** Four choices, in `crates/mold/src/silicone_core.rs` and `silicone.rs`.

1. A split silicone mold refuses a cavity whose silicone the split would cut off from both halves (`silicone.core.loose`). The message names the cavity and the plane, and points at `--open-mold`.
2. The test is exact for the part's mesh; it samples nothing, so no cavity is too small for it. The mesh is cut just off the plane, on each side. The closed curves of the cut bound the outside and each cavity. A connected piece of the part's surface beyond the plane has one body of silicone along it, so it joins the regions whose curves it carries. A cavity that is not joined to the outside in this way is a loose core. A mesh that is not closed at the plane is refused (`silicone.core.unresolved`), because a loose core cannot be ruled out there.
3. `--open-mold` (silicone processes only, no `--parting`) makes a cylinder of silicone that ends at the part's flat base and stands the RESIN-BOX wall past the part's other end, with the scaled part cut out of it. The silicone past the other end joins the core to the block, so the mold is one body. Its radius is the part's largest radius about the middle of its footprint, scaled, plus the wall. No split, spout, gate, vents or keys.
4. The block opens at an end of the part (lowest or highest) that has a flat face and where the test of choice 2 finds no loose core. If both ends qualify, it takes the one with the larger flat face, then the lower one. So the cup opens at its base, not at the flat rim of its mouth, whichever way up it stands. A part with a pocket in each flat end is refused (`silicone.open.loose`): a split between the pockets holds both cores.

**Why.** The issue's repro: the mouth-down cup gives three bodies (443 + 98 + 101 cm3); the third is the silicone in the cup, standing loose on the lower half. The first version of this change sampled a 2 mm grid, which missed small cavities, and ended the open block at the mouth, which left the core a separate plug. Both were found in review. The wall is RESIN-BOX (1/2 in, Smooth-On bulletins p. 2); the cylinder is our own shape. For the issue's cup the open mold takes 422 cm3 of silicone (computed from the script: the cylinder less the scaled cup) against 642 cm3 for the closed mold. The issue's 327 cm3 is a hand figure for thinner walls (10 mm, and 12 mm under the cup).

**Dropped.** A bridge or a key that holds the core in a split mold: no source sizes one, and the issue accepts a refusal with the reason. A finer grid: any step misses something smaller. Rays straight up from the cavity's wall: they refuse a through hole with draft, whose silicone is joined through its middle. Counting bodies in the rust lane: the bodies come from SolidCraft, so that test runs in the mold make lane (two for the closed mold, one for each open mold). The cup in the fine-mesh volume comparison (`crates/machinability-web/tests/fine_mesh.rs`): it is the first test part with large curved faces, and the web reader's 0.1 mm mesh differs by more than 1 % in volume from its 0.005 mm mesh; the other checks there still apply to it.

**Cost to change.** The test is one function, `loose_core`; the end is chosen in `open_end`; the shape is the three commands of `open_script`.
