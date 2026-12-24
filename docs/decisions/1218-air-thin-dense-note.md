---
issue: 1218
summary: "mold air: a pocket no wider than the grid says its volume is not reliable in its own finding; a plateau the grid covers gets no crowns of its own, so a dense flat top takes seconds; the note of small high points may still depend on the mesh"
---

## CamCraftLabs#1218 - thin ribs, dense flat tops, and the note of small high points

**Decided.** Three things, one per limit of CamCraftLabs#1218.

1. A pocket the grid cannot measure its width of says so in its own finding. Each `RESIN-AIR`
   finding now carries `width_mm` (the narrow width the check can tell: the least of what the
   volume reads on the grid and what the pocket's roof faces are) and `grid_limited`; when the
   pocket is narrower than two grid steps, or nothing says its width, the finding adds that its
   volume is not reliable (`air.thin`, `air.thin.unknown` in the catalog).
2. A plateau at least four grid steps wide in every direction (its least width over its convex
   hull, `air_crowns::narrow_width`) is covered by the grid's own columns: it gets no crowns of
   its own, and its high point rides on the columns' spans instead of the peak loop. Crowns are
   for a crown, a tip or a thin rib between the grid lines; a plateau the lines cover is sampled
   by the lines exactly, as `air_columns` computes, so the crowns repeated what the columns
   already said, once per triangle of the mesh.
3. The note of small high points may depend on the mesh. The count and the places of the pockets
   and of their volumes do not (CamCraftLabs#961, and the random-block test), but the note counts
   high points that fall between the grid lines, and whether one of them is a note, a pocket or
   silence turns on the joins of its crown, which the mesh's ties can move. This PR narrows the
   dependence: a covered plateau (decided 2) no longer contributes a note at all, so notes come
   only from features between the lines. It corrects the line of
   [961-trapped-air.md](961-trapped-air.md) that "the answer does not depend on how a face is
   divided into triangles": that holds for the pockets and their volumes only, the note aside.

**Why.** The audit of #1218 measured a rib of 0.5 to 1.5 grid steps reading from nothing to half
again too much at every angle, a 100 x 100 x 10 mm flat top cut into 158,400 triangles taking
25.7 s, and the note counting 2 high points on one mesh of a box and 1 on another. With the
crown skip a 100 x 100 x 10 mm top cut into 32,764 triangles runs in 0.11 s for both pours
instead of 0.58 s (release build, this machine), and the time now grows with the mesh no longer
quadratically: 73,724 triangles take 1.3 s and 131,068 take 2.5 s, where the audit measured
25.7 s for 158,400 before; the finding of a thin rib now says its volume is not reliable, which
is what the issue asked for until a finer measure exists.

**Dropped.** A finer grid where the part is thin, and the width of a rib from its faces instead
of from whole steps: both would change every volume of the check, and the issue accepts the
finding saying so until then. The width of the roof faces is used only as one of the two reads
of the width, never as the volume. A profile-driven speed-up of `crown` and `between` (they scan
the triangles of each grid square, so their cost stays with the mesh's density): the skip removes
the work for the flat tops the audit measured, and a mesh that is dense everywhere is dense in
its crowns too, where only a finer measure of the volume can say the columns are enough. Making
the note mesh-free: the joins of a crown between the lines are the mesh's own ties; a stable
count would need the volume measure of dropped 1, which reads the shape off the lines instead of
the ties.

**Cost to change.** The two reads of the width and the two-step bound are one function each
(`narrow_width`, the pocket loop of `air.rs`); a finer grid or a face-built volume would replace
them and the `grid_limited` flag with them. The cover bound (`COVER`, four steps) and the crown
skip are in `air_crowns.rs`; a plateau shape the hull hides (an arm or a hole narrower than the
cover) is kept on crowns, so raising the bound only loses coverage the columns do not have.
