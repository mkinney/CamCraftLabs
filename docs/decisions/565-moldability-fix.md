---
issue: 565
summary: "the Moldability plugin changes the open design: `solid.draft` to the rule's limit and one `solid.fillet` of sharp inside edges, each one undo step, deleted again when a targeted finding stays or a new one appears"
---

## CamCraftLabs#565 - Moldability changes the design: draft and inside corners

**Decided.** The plugin gets two entries that edit the open design: `fix-draft` (the `solid.draft`
steps the mold check already offers, about the parting plane, to the rule's limit) and
`fix-corners` (one `solid.fillet` of the sharp inside edges, radius the rule's smallest, rounded up
to 0.01 mm). The install now asks for `solid.draft`, `solid.fillet` and `timeline.delete`. A fix
takes a design with one body. The part is checked again after the commands; the change is deleted
when a targeted finding is still there or any rule has more findings than before. One press is one
undo step.

**Why.** Both edits are the ones the owner's research note on CamCraftLabs#565 puts first. Using the
rule's own limit as the target keeps the check and the fix from disagreeing. Refusing on a new
finding means a fix never trades one problem for another without the user seeing it.

**The check changes too.** Where three roundings meet, SolidCraft writes a B-spline corner patch,
and its leaning mesh triangles made the rounded corner read as 12 sharp edges. The edge test now
takes the normal of a face whose mesh points lie on a sphere (within 0.001 mm, leaving out at most a
quarter of them as chord midpoints) from that sphere. A face that is not such a sphere is read from
its mesh as before.

**Dropped.** The note's larger draft values (1 to 1.5 deg): they need a second set of numbers beside
`data/mold/rules.json`. Rib and boss thinning (they stay advice; the finding's text gives the
target), thick-section coring, and changing a radius that is too small but not sharp.

**Cost to change.** Local: `crates/moldability-plugin/src/fix.rs`. A new command in the list shows
on the install review again.
