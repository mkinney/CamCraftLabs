---
issue: 1669
summary: "Machinability: a fix never swaps an expression for a number. Chamfer instead of the round turns the Fillet feature into a Chamfer feature with SolidCraft's `solid.convert_blend`, which keeps the expression of its size (replaces item 1 of CamCraftLabs#573); Grow the radius writes a number only over a radius that is proven to be plain numbers"
---

## CamCraftLabs#1669 - Machinability: a fix keeps the expression of a size

**Decided.**

1. **Chamfer instead of the round** is one `solid.convert_blend` with `target` `chamfer` on the Fillet feature. The feature keeps its place in the timeline, its name, its edges, its body and the expression of its size, so a parameter that drove the radius drives the chamfer. `solid.convert_blend` takes the place of `timeline.redefine` in the plugin's allowed commands (22, as before). When SolidCraft refuses the change, the fix says why and the design stays as it was.
2. **Grow the radius to the tool** sets a number (`timeline.edit`). It does so only when the radius is proven to be plain numbers (`7`, `7 mm`, `1/4 in`): digits (also full-width) with at most one decimal point, an exponent that touches its digits, `+ - * /`, brackets, and the length units of SolidCraft's own table (`crates/doc/src/expr.rs`, v0.78.0) after a number or a bracket. Every other radius is refused with the expression in the reason, and nothing changes. So a size that only looks unusual (`2,5 mm`, `2^3 mm`, `pi * 2 mm`) is refused too, and the reason says only that it may depend on a parameter.

These two are the only fixes of the Machinability and Moldability plugins that change a feature of the user. All others add features of their own (`solid.fillet`, `solid.cylinder`, `solid.offset_face`, `solid.draft`, the jaws, the mold), and delete only what the plugin itself made.

**Why.** `timeline.redefine` was refused in every design ("Fillet2 is not a solid.chamfer feature", SolidCraft 0.78.0), so the fix of CamCraftLabs#573 never worked. The first repair deleted the Fillet feature and added a Chamfer feature with a number: with the radius driven by a parameter of 7 mm, the chamfer stayed at 7 mm when the parameter went to 5 mm, and nothing said so (review of CamCraftLabs#1707). The sequence tests `driven-chamfer.json` and `driven-radius.json` hold both rules in a mm and in an inch design.

**Dropped.** A list of what is a name: each gap in it writes over a driven radius without a word, as `2 dm` and `2 e3` did, which SolidCraft reads as 2 x the parameter `dm` or `e3` (second review of CamCraftLabs#1707). With a list of what is plain, a gap only refuses. Delete and add with the fillet's expression copied: the feature would still lose its name and its place in the timeline. Changing the parameter to the tool radius: it may drive other sizes too, so that is the user's choice.

**Cost to change.** `chamferfix::bevel_edit`, `driven.rs` of the plugin and the allowed commands.
