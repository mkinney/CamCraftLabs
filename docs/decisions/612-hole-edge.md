---
issue: 612
summary: "new rule MACH-HOLE-EDGE: a web under `min_wall` beside a hole is costly, a centre under 1.5 x D from a side face is a note (a strength rule for joints); the cited pages are not read yet (`source_checked: false`); a hole is left out as a notch only when its own wall is missing where the side face lies"
---

## CamCraftLabs#612 - machinability: thin webs beside holes (MACH-HOLE-EDGE)

**Decided.**

1. **New rule id `MACH-HOLE-EDGE`.** A web under `min_wall` to a flat side face or to a parallel hole is `costly`. A hole centre under 1.5 x the diameter from a side face is a `note`, and its text says that this is a strength rule for joints, not a cutting rule.
2. **The sources are not checked.** The issue gives the books and pages (Leed p. 93; Josephs and Huston pp. 14 and 40; MIL-HDBK-5J p. 8-3). Nobody has read those pages for this rule, so `source_checked` is `false`, `pages` is empty and each finding says "(page not yet checked)". `PAGES_NOT_YET_READ` in `crates/machinability/tests/sources.rs` lists it as an exception to the checked-source test.
3. **A notch is left out only when the hole's own wall is missing.** Two things must hold: a side face whose plane passes through the cylinder touches or borders the cut, and the triangles of the cylinder leave the direction of that face open over more than half of the depth they share. A hole without triangles counts as closed.
4. **The side faces are looked for over the whole depth of the hole, not at sample depths.** The depths where the first face beside the hole can change are the ends of the mesh edges in the plane through the hole axis and the face normal. One ray between each two neighbouring depths covers the part between them. A part shorter than 0.001 mm is taken as model noise. A side face that leans (up to 0.02) is measured where it is nearest.
5. **They are looked for in every direction around the axis, and the web is the shortest one.** A face that starts beside the line along its normal (a step in the side, the corner of a pocket) is measured from the axis through its nearest edge. The directions where the first face can change are those of the mesh corners and of the points where a mesh edge passes an end of the hole; one section between each two neighbours covers the sector between them. So the 1.5 x D note also counts the distance to such an edge.
6. **Known limits.** A side face whose plane passes through the hole and that meets the hole wall gives no web (there is none at that place), also when another part of the same face leaves one. A face that is partly hidden behind a slanted edge is looked for at the mesh corners only: a part that shows just between two crossing edges can be missed. The face in front of it is then nearer to the hole.

**Why.** A check that drops a hole says "no problem" about it. The first versions decided from the side face alone. With a tight tolerance a real notch was missed; with a wide one, a closed hole 0.086 mm past a pocket corner was taken for a notch, and its 0.60 mm web to the next hole was not reported. The wall of the hole answers the question directly, so the tolerance on the side face now only picks candidates.
The side faces had the same kind of gap: rays at five fixed depths missed a 0.50 mm web over the first millimetre of a hole 15 mm deep, and rays only along the face normal missed a 0.54 mm web when the step in the side began 0.5 mm past the axis.

**Dropped.** More sample depths or directions: there is always a part between two of them. Rays along the face normal at offsets across the hole: they give a web longer than the shortest one, and miss a corner past the width of the hole. A smaller or capped tolerance: it makes the wrong answer rarer, not impossible. The covered angle of the whole hole: a crossing hole or a slanted end also lowers it.

**Cost to change.** The limits are `min_wall` and `EDGE_RATIO` in `hole_side.rs`. When someone reads the pages: fill `pages`, set `source_checked`, and remove the id from `PAGES_NOT_YET_READ`.
