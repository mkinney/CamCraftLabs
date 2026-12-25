---
issue: 1201
summary: "Two faces that share no area, or only touch along a line, are no vise pair; while a later setup still cuts one of them the stock holds the part. MACH-HOLD may be added"
---

## CamCraftLabs#1201 - a vise pair must share area

**Decided.** Jaws close only on two plane faces that lie opposite each other. `pair::every`, and
with it `narrowest_pair`, `gave_way`, the plan's `hold`, the advice and the drawn jaws, leaves out
two faces whose common area is no more than a strip of `TOL` (0.001 mm) round the band that they
share. A setup that was held only by such a pair becomes `Hold::None`, and MACH-HOLD fires for it:
`WillFail` when no setup of the plan is held, else `Costly`.

Whether the stock can still be gripped is another question, with one answer for the plan's line and
the advice: `pair::stock_gap`. While a later setup cuts one of the two faces, the jaws close on the
block and not on the finished faces, so these need not lie opposite each other. The setup is then
`Hold::Stock`, the advice is `raw_stock`, and there is no MACH-HOLD finding.

The reason text `holdways.shared.none` ("0 mm² (they do not lie opposite each other)") and its
entries in the nine locales are removed: no pair with zero area reaches the advice.

**Why.** From the four sides with the stock faces cut, `tray971_low` was offered a vise on faces 4
and 8. The bottom pad (face 4) lies under the hole of the top rim (face 8), so the jaws would press
on air and twist the part. The pair passed because the checks compare the boxes round the faces.

The two faces touch along a line. With the exact test `area > 0`, rounding brought the vise back when
the part was turned (areas of about 1e-13 mm²), so the limit is a strip of the tolerance that the
other checks of the pair use.

With the sides before the top and the bottom, the back of the same tray is cut first, and later
setups cut faces 4 and 8. Leaving the pair out there too gave a false MACH-HOLD, against the advice
that the raw stock holds the part.

All 181 stored B-rep parts of `data/`, from nine sets of sides, with and without the stock faces cut,
for vises of 60 and 101.6 mm (6516 runs), give the same analysis as `main`, but for one setup, at
both vise widths: the back of `tray971_low` from the four sides with the stock faces cut. It goes from
`Vise { faces: [4, 8] }` to `Hold::None` and from the advice `vise` to `soft_jaws`. MACH-HOLD is
added for it, the one of the right setup goes from `Costly` to `WillFail`, because no setup of the
plan is held any more, and the score goes from 10 to 6.3. No other finding changes.

**Dropped.** Leaving the pair out only in the advice: the plan's line would still name the faces.
Only in `plan::hold_before`: the advice would still name them. Asking for a larger shared area, such
as `min_grip` squared: that is a rule about how good a grip is, which the choice between the pairs
answers, and it would change parts that the issue does not name. A new `Hold` kind for soft jaws: it
would change what MACH-HOLD counts, beyond the issue.

**Cost to change.** The limit is one line in `pair::pair`. A rule that wants faces which face apart
but share no area (a strap clamp across two offset faces) can start from `pair::facing`. The removed
text would have to come back in English and in the nine locales.
