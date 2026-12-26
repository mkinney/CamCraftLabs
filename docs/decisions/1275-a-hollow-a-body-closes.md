---
issue: 1275
summary: "Where two bodies touch, the shared area is cut out of both surfaces, so a hollow that a touching body of any outline closes is joined to nothing; on a round end the text that says the stretch is not measured also says that the list of faces is not complete"
---

## CamCraftLabs#1275 - mold stretch: a hollow closed by a second body, and the face list on a round end

**Decided.** Two choices, one per point of the issue:

1. A triangle lies in the joint of two bodies over the area where another triangle lies on it,
   within 0.001 mm, facing the other way (`stretch_joint.rs`). That area is cut out, and what is
   left of the triangle is kept as open pieces. The surface is joined over the open pieces only
   (`stretch_space.rs`), so it is parted along the outline of the joint, as it is parted along the
   board. A hollow that a touching body closes is then joined to nothing, whatever the outline of
   that body. A point in a joint holds no silicone.
2. On a round end, where the stretch is not measured, the finding that says so
   (`stretch.unsquare.why`) also says that the list of faces is not complete: only the faces where
   the silicone stands between two walls of the part are named. It stands there also when no face
   is named, as on the bottle-shape along +X.

**Why.** The issue reproduced 27 faces "in a hole, a pocket or a hollow" on the stored mold halves
`make/resin-boss.halves.brep.json` along +Z, while a grid fill of the empty space with the board
closed reaches none of them: the surface of a hollow runs on into the joint of the two bodies, so
the hollow counted as open. The joint is an area, so it is looked for as an area. A part with no
such area is joined exactly as before, so no finding of a part of one body can change. The two
normals must be within 2.6 degrees of opposite, and the whole of the shared area within 0.001 mm.

On the round end, the faces that `main` listed - the flutes of the fluted cup, 33 faces of the
keychain, the side of the bottle-shape - are faces of a round surface that the sampling and the
joins reach differently. A rule that named them all would be worked out by hand on the three parts
of the issue and still miss the parts nobody checked, so the text now says what the list is.

**Dropped.** A test at the corners of the triangles, the first version of this change: a contact
face with a corner outside the contact stayed open, so only a body with the same outline closed
the hollow, and the two faces at a lip sharper than 60 degrees passed for two bodies, which lost a
true finding. A ray cast from each corner: it grazes the faces beside the corner and answers as if
the material were there. Joining per body: the mesh carries no body ids, and the two bodies arrive
as one part. A gap of some millimetres that still counts as a joint: no length goes into the tool,
the reason #1219 dropped its lengths. The sentence on the list of faces beside the named faces:
it is not shown when no face is named. Naming every face on a round end by a rule: see above. The
two text points of the review of CamCraftLabs#1261 (the unsquare text that speaks of a number no
longer given, and the docs sentence that reads as if the side with draft is used as typed): a small
follow-up of their own, not a point of this issue.

**Limit.** Two round faces that touch count as a joint only where their meshes agree. Meshed apart
from each other, the flat triangles stand off by up to 0.1 mm, and the hollow behind them keeps its
finding: one too many, not one too few. The docs page says so.

**Cost to change.** Choice 1 is `stretch_joint.rs` with one length, `JOINT_MM`, and its use in
`stretch_space.rs`. Choice 2 is one text in the eight locales; a rule for the round-end faces would
replace the sentence and its translations.
