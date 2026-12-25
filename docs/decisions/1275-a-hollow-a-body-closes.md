---
issue: 1275
summary: "A corner in the joint of two bodies joins nothing, so a hollow that a touching body closes is joined to nothing; an isolated face that stands partly in the open takes the square line out along its normal; on a round end the text says that the list of faces is not complete"
---

## CamCraftLabs#1275 - mold stretch: a hollow closed by a second body, and the face list on a round end

**Decided.** Two choices, one per point of the issue:

1. A corner of the surface lies in the joint of two bodies when another triangle of the mesh lies
   on it, within 0.001 mm, with its normal turned against the corner's own triangle
   (`dot <= -0.5`): the material of the two bodies is between them, and the empty space does not
   run through. Corners in the joint join nothing (`at_a_joint` in `stretch_space.rs`), so a hollow
   that a touching body closes is joined to nothing. A face that no join reaches at all, that looks
   at the opening, and whose middle stands partly in the open rather than wholly under the other
   body takes the square line out along its normal as its way (the second pass of `Space::new`):
   a face of a joined set keeps the answer of the joins, for the board-closed recess of a mug is
   one set whose way out is the board.
2. On a round end, where the stretch is not measured, the finding text says that the list of faces
   is not complete: only the faces where the silicone stands between two walls of the part are
   named (`stretch.inside.why.unmeasured`, shown in place of `stretch.inside.why` when no number
   is given).

**Why.** The issue reproduced 27 faces "in a hole, a pocket or a hollow" on the stored mold halves
`make/resin-boss.halves.brep.json` along +Z, while a grid fill of the empty space with the board
closed reaches none of them: the surface of a hollow runs on into the joint of the two bodies, so
the hollow counted as open. The joint test is a point-on-triangle test, not a ray cast from the
corner: a ray grazes the faces beside a corner and answers as if the material were there, on turned
parts as much as on two bodies. The corners of one body's own edge do not face across it, so a face
and the face beside it meet at any angle up to square without their normals turned against each
other. The second pass keeps the answers of CamCraftLabs#1219: the face on top of the web in the
arm test has every corner in the joint, but it stands open over the slot, and without the pass its
finding would be lost, and a lost finding is worse than one too many. The second pass asks for a
face of one alone, not the root of a joined set: the first version fired on the root of the recess
of the stored mug, whose way out is the board, and named its ceiling and wall again. The contact
faces of a closed hollow (the ring of the top of the base, the centre under the other body) and
the slivers of the resin-boss cavity are in the joint or joined by the first pass, so they are not
named. Verified: the 9 tests of `stretch_pieces`, the 12 of `stretch_1219_space` and the 7 of
`stretch_1219` still pass; two touching blocks with a recess give no finding, and the same with a
1 mm gap keeps one; the resin-boss halves along +Z give no finding. On the round end, the faces that `main` listed - the flutes of the fluted cup,
33 faces of the keychain, the side of the bottle-shape - are faces of a round surface that the
sampling and the joins reach differently. A rule that named them all would be worked out by hand on
the three parts of the issue and still miss the parts nobody checked, so the text now says what the
list is.

**Dropped.** A ray cast from each corner to find the joint: the false positives above. Joining per
body: the mesh carries no body ids, and the two bodies arrive as one part. A gap distance for the
joint (a corner is in the joint when the other body lies within some millimetres): no length goes
into the tool, the reason #1219 dropped its lengths; with the point test a touching joint of any
tightness joins nothing and a real gap of any size keeps its finding. Naming every face on a round
end by a rule: see above. The two text points of the review of CamCraftLabs#1261 (the unsquare text
that speaks of a number no longer given, and the docs sentence that reads as if the side with draft
is used as typed): text changes with the texts of the eight locales to follow, a small follow-up of
their own, not a point of this issue.

**Cost to change.** Choice 1 is one file, `stretch_space.rs`: the joint radius `JOINT_MM` is the one
knob, and the second pass is one loop with three conditions. Choice 2 is one text id, one branch in
`inside_hit`, and the text of it in the eight locales; a rule for the round-end faces would replace
the text and its translations.
