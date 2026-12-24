---
issue: 1201
summary: "Two faces that share no area are no vise pair: the pair is dropped where it is built, so the plan's line and the advice drop it together and MACH-HOLD may be added"
---

## CamCraftLabs#1201 - a vise pair must share area

**Decided.** Two plane faces whose overlap area is zero are not a pair at all: `pair::pair`
(the one place a `Pair` is built) drops them, so `every`, `narrowest_pair`, `gave_way`, the
plan's `hold` and the hold-ways advice all stop offering them together. The plan's line and
the advice therefore agree by construction, and a setup that was held only by such a pair
becomes `Hold::None`: MACH-HOLD fires for it, and when no setup of the plan is held the
finding is `WillFail` ("cannot be made as designed") instead of `Costly`. The reason text
`holdways.shared.none` ("0 mm² (they do not lie opposite each other)") and its eight locale
entries are removed: no pair reaches the advice with zero area, so the message is unreachable.

**Why.** The issue's part `tray971_low` offered a vise on faces 4 and 8 from the sides with the
stock faces cut: the bottom pad (face 4, z 0) lies under the hole of the top rim (face 8, z 20),
so the two faces share no area and the jaws would press on air between them, twisting the part.
The pair passed the geometric gates because they compare the *boxes* round the faces (the pad's
box is inside the rim's), and only the reason admitted the 0 mm². Fixing it where the pair is
built keeps the plan's line, the advice and MACH-HOLD on one answer: the issue's "why it is not
a small fix" is exactly that a advice-only drop would leave the line naming the pair. The
contact machinery already treated a zero-area pair as touching nothing (`Pair::contact` skips
them), so nothing that counted on such a pair loses information; the score change is the
finding MACH-HOLD, which the issue accepts ("`MACH-HOLD` can be added, and the score changes").

On the 109 stored brep parts of `data/machinability/parts` and `data/mold/test-parts`, from the
top, from the six sides, from +x, from the four sides, from the four sides with the stock faces
cut, and from the six sides with the stock faces cut (654 runs), the only change is the issue's
own case: `tray971_low` from the four sides with the stock faces cut, where the back setup loses
`Vise { faces: [4, 8] }`, MACH-HOLD goes from one `Costly` to two `WillFail` (no setup of the
plan is held any more), and the score goes from 10 to 6.3. No finding main gives is lost.

**Dropped.** Dropping the pair only in the advice (`holdgeo`): the plan's line would still name
faces 4 and 8, and the issue asks for the line and the advice to agree. Dropping it only in
`plan::hold_before`: the advice and MACH-HOLD would still count the pair. Keeping the
`holdways.shared.none` message as a guard: unreachable after the fix, and a dead text in eight
locale files. A new `Hold` kind for soft jaws or stock: the plan's `Hold` models the ways that
count for MACH-HOLD (vise, wide vise, stock, seat); the advice already offers `stock_left` and
`soft_jaws` for this setup, and widening `Hold` would change MACH-HOLD's meaning beyond the
issue.

**Cost to change.** A future rule that wants faces that face apart but share no area (for
example a strap clamp across two offset faces) would need its own pair notion; `Pair` stays
"the faces the jaws close on". Re-adding the message means adding the key back to the English
text and the eight locales.
