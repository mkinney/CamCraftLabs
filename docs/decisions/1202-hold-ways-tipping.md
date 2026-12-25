---
issue: 1202
summary: "the contact of a pair the vise takes firmly counts twice against a pair that is not firm, so a thin plate with crossed ribs is held by its sides and not by the rib tips, and a narrow strip does not win over much more contact; the words about a small grip name the contact of the two faces alone and are left out when the lands together reach over 4/5 of the height, and the clamps on a plate say to check that the part cannot tip when it stands high on a narrow foot"
also_issue: 1084
also_summary: "the contact of a pair the vise takes firmly counts twice against a pair that is not firm, so a thin plate with crossed ribs is held by its sides and not by the rib tips, and a narrow strip does not win over much more contact; the words about a small grip name the contact of the two faces alone and are left out when the lands together reach over 4/5 of the height, and the clamps on a plate say to check that the part cannot tip when it stands high on a narrow foot"
---

## CamCraftLabs#1202 - ways to hold: the firm grip, the contact of the two faces, and the words about tipping

**Decided.** Three shapes the triage of CamCraftLabs#1092 left over (the audit in the issue), all in
the ways to hold of CamCraftLabs#1084:

- A pair the vise takes *firmly* — low on the part, over 1/5 of its height, and not hollow, the
  `firm` of `src/pair.rs` — gives way to another pair that this vise takes now and that is not firm
  only when that one has more than 2 x its contact (`WHOLE`, the factor that CamCraftLabs#1084 gives a pair that holds all of the part). With less, the
  pair that is not firm gives way to it. So a 95 x 95 x 6 mm plate with two crossed ribs 4 wide and 8
  high in the middle is held by the sides of the plate (95 mm apart, 602 mm² of contact), and not by
  the rib tips (14 mm apart, 744 mm², 1.24 x as much), however the faces are written and from which
  end. A firm pair that shares only a strip of 3 x 40 mm does not win over 30 x 40 mm of contact.
- The words about a small grip (`holdways.reason.vise_small`) name the contact of the two faces
  alone (`Pair::shared`), and not the height the lands that count with them reach: two bosses above
  each other no longer pass for a grip of 16 mm when the jaws close on the top of one D8 boss, 8 mm
  of a part that stands 40 mm tall. A contact within a tolerance (1e-3 mm) of 1/5 of the height
  counts as less: the mesh of a round face sits a hair either side of it, and the boss of the audit
  touches exactly its fifth. This holds for flat faces too: a flange of exactly 1/5 of the height now
  gets the words, and got none before.
- No words when the lands that count together reach over 4/5 of the height or more
  (`Pair::stretch`, from the lowest to the highest land with the gaps between them, against `REACH` in
  `src/holdgeo.rs`): what they leave free at the ends is then no more than the 1/5 that the same rule
  calls small. So the grooves of one side hold the part over its height, as they did in
  CamCraftLabs#1084, also with a chamfer or a step at the top and the bottom edge.
- The clamps on a plate say, as the vise does, to check that the part cannot tip: when the part's
  narrowest width square to the tool — the foot it stands on — is less than 1/5 of its height
  (within the tolerance), the reason adds "the part stands {t} mm tall on a foot {h} mm deep: check
  that it cannot tip" (`holdways.reason.plate_tips`, after both the plate wider than the vise and
  the plate whose far sides stay). A 150 x 120 x 15 mm plate with five ribs across it, 3 wide and
  10 high, stands 150 mm tall on a foot 25 mm deep.

**Why.** The audit named the three shapes and what each reason should say. The tips of the crossed
ribs are high above the end that the part stands on, and won with little more contact. The two boss
tops are 12 mm apart; a jaw lower than both bosses touches only one, so the reach that lets the second
boss count in the choice of the pair must not let it stand in for the contact in the words. The clamps
press a part that stands high on a narrow foot the same way the vise grips little of a tall part: the
same 1/5, the same words to check. The advice is information: no finding, score or MACH-HOLD changes
on the stored parts. The pair that the plan names does change on some of them, from one side at a
time; the pull request lists them.

The 2 and the 4/5 are our own numbers; no source gives them. The stored part `keychain` bounds the 4/5:
its jaws touch seven letters that reach over 88 of 105 mm (0.84), and the words would say that they
touch only the 12.9 mm of one.

**Dropped.** A firm pair that wins over any amount of contact, as this decision first had it: the
review found a part where the jaws moved from 1200 mm² to a strip of 120 mm². Lands that must reach
both ends of the part to the tolerance: any edge break brought a false warning on a grooved side. 0.9
of the height for them, the example of the review: `keychain` still got the false warning.
Tightening the reach rule so the two boss faces do not count together: the merged
height feeds the choice of the pair (`enough`, `whole`), and the grooves of one side would lose
their full-height grip. The words now read the contact of the two faces and their stretch instead.
Raising 1/5 (`SMALL`) as the warning threshold: the boss of the audit sits exactly on it, and a
tolerance at the threshold answers that without moving the number the docs name. Measuring the foot
of the clamps as the seat face's own extent: the narrowest width square to the tool (`across`) is
the number the audit names (25 mm), and it does not depend on which face the part sits on. Writing
this in `1084-hold-ways.md`: one file per PR (docs/decisions/README.md), so this file is indexed
under CamCraftLabs#1084 as well (`also_issue`).

**Cost to change.** The firm rule is one comparison in `Weighed::gives_way` (`src/pair.rs`). The
words of the vise are one condition in `holdgeo::offer()`, the constant `REACH` there, and the
`stretch` field `Pair` carries from `reach`. The words of the clamps are one condition in the same
function and one text key in English and every locale. The tests are in `hold_ways_area.rs`,
`hold_ways_boss.rs` and `hold_ways_lands.rs`.
