---
issue: 336
summary: "machinability reach with a minimum approach angle (plane floors square to Z from the top or bottom only; no edge-on reach on a face that turns away, `MIN_APPROACH` about 10 degrees, our own choice), the setup plan (faces and hold per setup) and MACH-HOLD (costly; will fail when no setup can be held; Fitzpatrick 3rd ed. pp. 659-662)"
---

## CamCraftLabs#336 - machinability: reach with a minimum approach angle, the setup plan, MACH-HOLD

**Proposed by the implementing PR; open for the owner.** The issue sets what is wanted; the points below are the choices it left open.

**Decided.**

1. **Floors.** A plane face whose normal is within about 1 degree of +Z (or -Z) is a floor when the top (or the bottom) is allowed and reaches at least half of it. A floor is cut from that side only: a side direction, which runs along it, does not count for it. Only Z, as the issue says ("planar faces normal to +Z are cut from the top"): a general rule ("a plane facing any allowed direction is that direction's floor") made the vertical riser of `edge_round` turned over a floor of the right side, and so a side setup for a wall that the bottom setup cuts by the flank.
2. **Edge-on.** A face that turns away from a direction somewhere (some normal points away from it by more than `MIN_APPROACH`) counts for that direction only where it faces the tool by `MIN_APPROACH` or more. `MIN_APPROACH` is 0.17, the sine of about 10 degrees: our own choice, not a number from a source. A face that never turns away (a plane wall along the tool, a fillet from a floor down to a wall) keeps its flank and steep reach as before.
3. **Two masks.** `Access::mask` is the reach above (setups, undercuts, the plan). `Access::touch` keeps the old contact for the wall heights of MACH-THIN-WALL, because the tool's flank along a wall measures the wall. Without it, `slot_plate` lost its thin-wall finding.
4. **Plan.** Each face that needs a tool goes to the setup that reaches most of it (the first on a tie). Stock faces need no tool (as before) and are not listed.
5. **Hold.** A vise pair: two opposite plane faces parallel to the tool, facing apart, not cut in this setup, sharing `min_grip` of height and of length (the existing setting, 3 mm), with nothing of the part past them below the top of the shared band. Else a seat: a bottom plane face, not cut in this setup, at least `min_grip` square, under the whole part. Else none.
6. **MACH-HOLD.** One finding per setup with no hold: costly, or will fail when no setup of the plan can be held (the issue's wording). Source: Fitzpatrick, *Machining and CNC Technology* 3rd ed., pp. 659-662 (fixtures for odd shapes, soft jaws machined to the part, a quick fixture with a locator pin, double-back tape for very thin work, vacuum chucks, rotary tables), read in the library copy. The plinth or tab fix has no page of its own in that book; it is the same fix as MACH-CLAMP's tab and dovetail.
7. **Overhang advice.** When a side setup cuts faces that lean out over the part (a normal pointing down by `MIN_APPROACH` or more), MACH-SETUPS names them and suggests a lollipop (undercut) end mill from the top, or a 4th axis or 3+2, before more side setups.

**Why.** The user's review of `loft_overhang` (60 x 40 x 24 mm, `--directions 6`): 3 setups (right, back, front) and no top, because the sides "reached" the block top edge-on. Now the plan is top, right, left, back, front. Each setup names its faces and its vise faces, the walls that lean out get the lollipop and rotary-axis advice, and 12 % of the block top under the boss is out of reach.

**Dropped.** A flank-depth limit (a wall cut by the flank only as deep as `max_depth_ratio` tool diameters): considered, not built, because it would still let a side setup cut the edge of a floor that the top cuts properly. Holding the whole plan in one sequence (a face cut in setup 1 as the clamp face of setup 2): the issue asks only that a clamp face is not cut in its own setup.

**Cost to change.** The constants are in `src/approach.rs` and `src/plan.rs`; `tests/hold.rs`, the unit tests of `approach.rs` and `expected.json` (`loft_overhang`: 5 setups) pin them.
