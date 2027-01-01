---
issue: 1669
summary: "Machinability, Chamfer instead of the round: the plugin deletes the Fillet feature and adds a Chamfer feature of the same edges, because SolidCraft's `timeline.redefine` cannot change the type of a feature (replaces item 1 of CamCraftLabs#573)"
---

## CamCraftLabs#1669 - Machinability: the chamfer takes the place of the Fillet feature

**Decided.** The fix runs `timeline.delete` on the Fillet feature, then `timeline.add` with a Chamfer feature of the same edges on the part's body, in one plugin run, so one Undo takes both back. `timeline.redefine` leaves the plugin's allowed commands (21 now). When a later feature fails without the fillet, or the chamfer does not build, the run fails and SolidCraft puts the design back.

**Why.** The first run of this fix in SolidCraft (the sequence test `inch-chamfer.json`, 0.78.0) was refused in a mm design: "Fillet2 is not a solid.chamfer feature". So the fix of CamCraftLabs#573 never worked. That decision dropped "delete and add" because a Fillet feature that also rounds other edges would lose them; the new Chamfer feature takes all edges of the Fillet feature, so none is lost.

**Dropped.** `solid.chamfer` with `after`, which keeps the place in the timeline: one more allowed command, and it takes points in the design's coordinates, so a part in a moved component would need another way (CamCraftLabs#1446).

**Cost to change.** The Chamfer feature is at the end of the timeline (or at its marker), not where the Fillet feature was. To keep the place: `chamferfix::bevel_edit` and the allowed commands.
