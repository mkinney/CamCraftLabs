---
issue: 1262
summary: "the contact of a firm pair counts twice against a pair that is not firm only while it fills at least as much of the box round it as the other's, so the L-shaped sides of a wall part give way to the underside and the top of its wall, while the sides of a plate with crossed ribs keep the count against the rib tips"
also_issue: 1202
also_summary: "the contact of a firm pair counts twice against a pair that is not firm only while it fills at least as much of the box round it as the other's, so the L-shaped sides of a wall part give way to the underside and the top of its wall, while the sides of a plate with crossed ribs keep the count against the rib tips"
---

## CamCraftLabs#1262 - ways to hold: a firm pair counts twice only while its contact fills its box

**Decided.** A pair the vise takes *firmly* (low on the part, over 1/5 of its height, not hollow,
the `firm` of `src/pair.rs`, CamCraftLabs#1202) has its contact count `WHOLE` (2) times against a
pair that is not firm and that this vise takes. That count is now the firm pair's only while its
contact fills at least as much of the box round it — the shared box the reason gives
(`Pair::shared`) — as the other pair's contact fills of its own (`Weighed::fill`, the contact with
material behind it over that box). A pair that fills its box better and has more contact is the
better grip, firm or not, and the firm pair gives way to it.

On the two stored wall parts of the audit — a 60 x 40 x 12 mm plate with a wall and a boss along
one end, `boss_wall_solid` and `boss_wall_cored` — the vise now takes the underside and the top of
the wall (faces 0 and 8, 12.0 mm apart) in every setup that had offered the L-shaped sides:
`boss_wall_solid` from +y (166.5 mm² of 60.0 x 9.0 mm), `boss_wall_cored` from +y and -y (68.8 mm²
of 30.0 x 7.7 mm, with the words about tipping, as before CamCraftLabs#1215). The sides (100.0 mm²
of 12.0 x 40.0 mm, about a fifth of the box) are no longer the pair, and the same part is held the
same way from both ends.

The same comparison reverts, in passing, the pair changes CamCraftLabs#1215 made on `edge_round`
(parts and solidcraft), `edge_round_chamfered` and `cross_holes` from -x. Each goes back to the
pair with the narrower opening, the more contact and the better fill: `edge_round` 20.0 mm apart
with 40.0 x 23.8 mm fully shared, not 40.0 mm apart with 942.7 mm² of 20.0 x 60.0 mm;
`cross_holes` 16.0 mm apart with 895.8 mm² of 24.0 x 40.0 mm, not 24.0 mm apart with 749.9 mm² of
16.0 x 60.0 mm. The audit named only the two wall parts; these four follow from the same rule and
are listed in the pull request.

The 95 x 95 x 6 mm plate with crossed ribs of CamCraftLabs#1202 is still held by its sides: its
contact fills 602 mm² of 14 x 95 mm (0.45), more than the rib tips fill of 95 x 95 mm (0.08), so
the count stays and the tips (744 mm²) give way to it (under 2 x 602 mm²). The tests of #1202 and
the two new ones on the wall parts hold all of this.

**Why.** The audit named the two wall parts and the defect: with #1215 "firmness does not look at
how much of its box the contact fills", so the vise moved to a pair whose contact is a rim of air
(about a fifth of its box) while the underside and the top of the wall — more contact, a fuller
box, the whole underside supported — were passed over. The comparison answers that with no new
number: the 2 x count is a weight for a grip that is substantial in its own right, not a licence to
prefer a rim over a fuller contact. The box is the one the reason already gives, the one the audit
quotes ("100.0 mm² of 12.0 x 40.0 mm").

A sparse contact is not by itself a bad one: the ends of a U-bracket fill 280 mm² of 40 x 50 mm
(0.14) and the drafted rib walls of `rib_tip_between` 108 mm² of 34 x 12 mm (0.27), and both are
good grips with material from jaw to jaw (CamCraftLabs#1084). The comparison is relative, so those
parts do not change: their firm pairs keep the count against the hollow thin-wall pairs they keep
out, and against every other pair the fill of the firm one is not worse.

The sweep: all 181 stored `.brep.json` parts, default settings and each of the six axes alone
(1267 runs). No finding, score, verdict, check, deduction, summary, mark or tool changes anywhere.
Only the ways to hold differ, and in 7 runs the pair in the setup plan: the three of the audit
above and the four #1215 reverts above.

**Dropped.** `solid` (at least half of the box, `src/pair.rs`) as the test for firmness: the audit
itself notes the sides of the #1202 plate fill 602 of 14 x 95 mm (0.45), under half, and must keep
the count; and the U-bracket ends fill 0.14. No absolute fraction separates the rim of the wall
part (0.21) from the sides of the plate (0.45) without also unfirming the U-bracket (0.14) and the
rib walls of `rib_tip_between` (0.27), whose hollow pairs would then win.

Making the underside/wall-top pair firm on the wall parts instead (relaxing `low` or `enough` for
it): from +y its contact lies at the far end from the end the part stands on, which is what `low`
is for, and on the cored part the contact of the two faces reaches 7.7 mm of a part that stands
40.0 mm tall — under the fifth, exactly as the words about tipping say. The pair wins on the fill
comparison instead, and the words stay true.

A new constant for the fill: the comparison carries no number of its own, and the two parts and the
plate bound it from both sides.

**Cost to change.** The fill of a pair is one field (`Weighed::fill`, from `Pair::contact`) and the
comparison is one closure in `Weighed::gives_way`. A different weight for firmness is one factor
there. The tests that bound it: the two wall-part tests of this decision, the plate tests of
CamCraftLabs#1202 in `tests/hold_ways_area.rs`, and the hollow tests of CamCraftLabs#1084 in
`tests/hold_ways_hollow.rs`.
