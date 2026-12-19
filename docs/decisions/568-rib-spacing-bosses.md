---
issue: 568
summary: "rib spacing is a third measure of MOLD-RIB (under 2 x the wall centre to centre costly, 2 to 3 x a note; the split our own); a boss joined to a wall or rib (at least half round, a sharp inside edge along its axis) is a boss, not MOLD-THICK, and a thick joint gets a MOLD-BOSS finding offering a 0.6 x wall connecting rib, with no boss-to-wall distance"
---

## CamCraftLabs#568 - Rib spacing, and bosses joined to a wall or rib

**Decided.** Rib spacing is a third measure of `MOLD-RIB`, not a new rule id: two neighbouring
parallel ribs on one level, whose lengths overlap, closer than 2 x the nominal wall centre to centre
are costly (the rule's severity), from 2 to 3 x a note. The limits are `spacing_ratio` 2.0 and
`spacing_note_ratio` 3.0 in `data/mold/rules.json`. A convex cylinder that goes at least half round
and meets a plane face along its axis at a sharp inside edge is a boss joined to that face; its wall
is checked as before, and MOLD-THICK is not reported again for it. When the joint is a thick section
(the thickest section of the boss, its hole and the joined faces within its radius plus one wall of
its axis, above the MOLD-THICK limit), a second `MOLD-BOSS` finding offers a connecting rib of
0.6 x the wall (the MOLD-RIB thickness limit) in its place.

**Why.** The `MOLD-RIB` row already cites the spacing (Malloy, Plastic Part Design for Injection
Molding, 2nd ed., Hanser 2010, Figure 4.33, p. 227: 2-3 x the wall), so one rule keeps one source
and one sketch, and the finding form and the plugin's rule list stay as they are. The 2 x / 3 x
split into costly and note follows the owner's research note on the issue; which end is costly is
our own choice, and the finding says so. The books cited for bosses (Malloy Fig. 2.57 pp. 66-67;
Campo pp. 222-223) say to join a boss to a wall by a thin rib rather than merge it as a lump, and
give no least boss-to-wall distance, so the finding gives none. Half round as the least boss, and
the joint's reach (radius plus one wall), are our own choices.

**Dropped.** A new rule id (`MOLD-RIB-SPACING`): it would duplicate the MOLD-RIB source and need its
own sketch, a stored part in `expected.json` and its SolidCraft output. The space between a rib and
a wall, and the height of the steel between ribs (Campo p. 548: under 4 x its width): not in this
PR; both stay listed as limits in `docs/mold.md`.

**Cost to change.** Local: `crates/mold/src/rib_spacing.rs`, `bosses.rs` and the MOLD-RIB limits of
`data/mold/rules.json`. A new rule id later needs the rule row, a sketch and a stored test part.
