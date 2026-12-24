---
issue: 1202
summary: "a pair the vise takes firmly never gives way to a weaker pair of the same class, so a thin plate with crossed ribs is held by its sides and not by the rib tips; the words about a small grip name the contact of the two faces alone and not the lands that count with them, and the clamps on a plate say to check that the part cannot tip when it stands high on a narrow foot"
also_issue: 1084
also_summary: "a pair the vise takes firmly never gives way to a weaker pair of the same class, so a thin plate with crossed ribs is held by its sides and not by the rib tips; the words about a small grip name the contact of the two faces alone and not the lands that count with them, and the clamps on a plate say to check that the part cannot tip when it stands high on a narrow foot"
---

## CamCraftLabs#1202 - ways to hold: the firm grip, the contact of the two faces, and the words about tipping

**Decided.** Three shapes the triage of CamCraftLabs#1092 left over (the audit in the issue), all in
the ways to hold of CamCraftLabs#1084:

- A pair the vise takes *firmly* — low on the part, over 1/5 of its height, and not hollow, the
  `firm` of `src/pair.rs` — never gives way to a pair that is no firmer of the same class (one the
  vise takes now, in a larger vise, or only in a later setup), and a pair that is not firm gives way
  to a firm one however little the two differ in contact. So a 95 x 95 x 6 mm plate with two crossed
  ribs 4 wide and 8 high in the middle is held by the sides of the plate (95 mm apart, 602 mm² of
  contact), and not by the rib tips (14 mm apart, 744 mm²), however the faces are written and from
  which end. The tips shared more area than the sides and won on that alone; a grip the vise takes
  firmly is a better grip than one with more area but no firmness, whatever the thin edges of the
  plate are worth.
- The words about a small grip (`holdways.reason.vise_small`) name the contact of the two faces
  alone (`Pair::shared`), and not the height the lands that count with them reach: two bosses above
  each other no longer pass for a grip of 16 mm when the jaws close on the top of one D8 boss, 8 mm
  of a part that stands 40 mm tall. A contact within a tolerance (1e-3 mm) of 1/5 of the height
  counts as less: the mesh of a round face sits a hair either side of it, and the boss of the audit
  touches exactly its fifth. No words when the lands that count together span the whole height —
  `Pair::stretch`, the reach from the lowest to the highest land with the gaps between them, is at
  least the height less the tolerance: the grooves of one side still hold the part over its whole
  height, as they did in CamCraftLabs#1084.
- The clamps on a plate say, as the vise does, to check that the part cannot tip: when the part's
  narrowest width square to the tool — the foot it stands on — is less than 1/5 of its height
  (within the tolerance), the reason adds "the part stands {t} mm tall on a foot {h} mm deep: check
  that it cannot tip" (`holdways.reason.plate_tips`, after both the plate wider than the vise and
  the plate whose far sides stay). A 150 x 120 x 15 mm plate with five ribs across it, 3 wide and
  10 high, stands 150 mm tall on a foot 25 mm deep.

**Why.** The audit named the three shapes and what each reason should say. The tips of the crossed
ribs are mostly air between them and the jaws bend nothing but the rib tips: 744 mm² of contact
over a 95 x 95 mm box, 14 mm of a 95 mm part, and not firm. The two boss tops are 12 mm apart with
air between them; a jaw lower than both bosses touches only one, so the reach that lets the second
boss count in the choice of the pair must not let it stand in for the contact in the words. The
clamps press a part that stands high on a narrow foot the same way the vise grips little of a tall
part: the same 1/5, the same words to check. As before the advice is information: no finding, score
or MACH-HOLD changes on the stored parts, and the plan's own line is untouched.

**Dropped.** Tightening the reach rule so the two boss faces do not count together: the merged
height feeds the choice of the pair (`enough`, `whole`), and the grooves of one side would lose
their full-height grip. The words now read the contact of the two faces and their stretch instead.
Raising 1/5 (`SMALL`) as the warning threshold: the boss of the audit sits exactly on it, and a
tolerance at the threshold answers that without moving the number the docs name. Measuring the foot
of the clamps as the seat face's own extent: the narrowest width square to the tool (`across`) is
the number the audit names (25 mm), and it does not depend on which face the part sits on. Writing
this in `1084-hold-ways.md`: one file per PR (docs/decisions/README.md), so this file is indexed
under CamCraftLabs#1084 as well (`also_issue`).

**Cost to change.** The firm rule is one comparison in `Weighed::gives_way` (`src/pair.rs`). The
words of the vise are one condition in `holdgeo::offer()` and the `stretch` field `Pair` carries
from `reach`. The words of the clamps are one condition in the same function and one text key in
English and the eight locales. The tests are in `hold_ways_area.rs`, `hold_ways_boss.rs` and
`hold_ways_lands.rs`.
