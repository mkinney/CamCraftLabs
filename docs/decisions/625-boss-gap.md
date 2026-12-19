---
issue: 625
summary: "MOLD-BOSS-GAP: a boss under 3 mm clear of a side wall, or two bosses under 2 x the wall apart, is costly (the clear gap is our own reading); each wall is judged on its own, and only a wall that the boss runs into or that a rib ties to it is left out; `source_checked` rests on the pages of the issue"
---

## CamCraftLabs#625 - A boss too close to a side wall or to another boss

**Decided.** A new part rule, `MOLD-BOSS-GAP`, costly, for injection. A boss less than 3 mm from a
side wall that it does not touch, or two bosses less than 2 x the nominal wall apart, give a finding.
The gap is clear: from the outside of the boss to the inside face of the wall, or to the outside of
the other boss. Each wall is judged on its own. A wall that the boss runs into is left to the joint
finding of `MOLD-BOSS`. A wall that a rib ties to the boss passes: two faces that the boss meets, that
turn away from each other with the metal between them, and one of which runs over at least half of the
gap. Every other wall near the same boss is still measured, and the nearest one is reported.
The round strokes of molded lettering (#620: islands at most 1.5 mm high, two or more on one face)
are not bosses for this rule, with a `MOLD-TEXT` note or without: the steel between them is no deep
blade, and a dot pattern would give one finding for each close pair.

**Why.** Both limits are those of the issue, from the two sources it names. The sources do not say if
the distance runs to the side or to the centre of the boss; the clear gap is our own reading and the
stricter one, and the finding says so. Half of the gap, and not all of it, is our own choice, because
a fillet between rib and wall ends the flat side of the rib early.

**Pages not read again.** The pages (PDF p. 13 of the design notes, PDF p. 46 of the EMME361 slides)
are those of the issue; nobody opened them again for this change. `source_checked` rests on the
issue, as in [569-side-action.md](569-side-action.md), and `docs/mold.md` says so.

**Dropped.** Leaving out a boss as soon as it is joined to anything: a rib to one wall then hid a
1.5 mm gap to another. Taking a joined face that shares an edge with a wall as the tie: a boss that
runs into one wall of a box corner would then hide the gap to the wall next to it.

**Limits.** A rib whose one side is tangent to the boss has only one sharp joint, so it does not count
as a tie and its wall can be reported. A rib near the boss but not joined to it counts as a wall.

**Cost to change.** Local: `crates/mold/src/boss_gaps.rs` and the `MOLD-BOSS-GAP` row of
`data/mold/rules.json`.
