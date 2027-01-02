---
issue: 1640
summary: "A bore whose axial ray meets nothing, with the floor face in the mesh, is open along its axis and gets no MACH-HOLE-BORE; an empty mesh keeps the could-not-be-measured finding"
---

## CamCraftLabs#1640 - A counterbore over a through hole is called a blind bore

**Decided.** In `bore::check`, the axial ray from the hole's centre towards its floor now
has a third answer. When it meets no triangle and the mesh carries the floor face, the
hole is open below its floor — a counterbore over a smaller through hole, for instance —
so the boring has its chip room however small the hole at the floor is, and no
MACH-HOLE-BORE is raised. When the mesh carries no triangle of the floor face (the
whole mesh empty, as `missing_mesh_cannot_pass_clearance` builds), the ray proves
nothing and the finding stands with "axial chip room could not be measured". A flat
floor, a cone tip and a pilot that ends blind still measure room as before, so those
blind cases keep the finding.

**Why.** The issue's part is a D6.6 through hole with a D11.2 counterbore: the ray
along the counterbore's axis leaves the part through the smaller hole and hits nothing,
and the check read "nothing hit" as "no room". The D / 4 allowance (Bralla, p. 4.53) is
room roughed below a closed floor for chips and tool clearance; an axis that runs into
the open is at least as good, whatever the size of the hole at the floor. The issue
accepts either silence or text that names the real limit; with the geometry decided,
silence is the honest answer, and the measured cases already name their limits.

**Dropped.** Reading the floor face's inner radius instead of casting the ray: the ray
already answers every coaxial case (flat floor, cone, pilot, open), and the floor may
be any face the reader gives. Treating every miss as open: that would let a part with
no mesh pass the clearance check, which the existing test refuses. Rewording the
finding instead of skipping it: a counterbore over a through hole has the room, so a
finding of any wording would be a false alarm.

**Cost to change.** The guard is one condition in `bore.rs`; a later chip-volume or
tool-clearance check would revisit it, and the floor-face test is the place to widen
or narrow what counts as open.
