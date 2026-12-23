---
issue: 1112
summary: "The MOLD-BOSS height runs from the plane the boss stands on to the top of the boss, over rounded or chamfered edges"
---

## CamCraftLabs#1112 - MOLD-BOSS: the height in the text leaves out a rounded top

**Decided.** `crates/mold/src/bosses.rs` measures a boss from the plane it stands on to the top
of the boss, not from the vertices of the cylinder faces alone. After the cylinder group is
found, a walk over the edges of the part adds the faces that close the top (a flat top, a
rounded edge, a chamfer or a dome: the kinds `plane`, `torus`, `cone` and `sphere`), taking only
faces that lie within the boss radius of its axis, and never a hole wall, a face the boss is
joined to, or the plane it stands on. The height is the distance between the level of the
standing plane and the highest point of that set along the axis, and `Boss::at` moves to the
middle of the same span, so `MOLD-BOSS-GAP` keeps its meaning of "the boss rises over half its
height". A boss with sharp edges keeps its old height and its old `at`: its top face is already
in the walk and its standing plane is at the end of the cylinder group.

**Why.** The medallion example (CamCraftLabs#970) has a raised center from Z 4.0 to Z 5.6 with
its top edge rounded by 1 mm. The fillet takes the top of the cylinder face down to Z 4.6, so
the old `height: g.t.1 - g.t.0` said 0.6 mm where the part is 1.6 mm high (CamCraftLabs#1112).
The wall measure of the finding does not use the height and was right; only the number in the
text was wrong.

**Dropped.**
- Reading the top from the bounding box or from every face near the axis: a wall or a neighbour
  the boss stands in front of would raise the top, so the walk is restricted to faces within
  the radius of the axis and skips joined and standing faces.
- Keeping `at` at the middle of the cylinder faces while the height grew: `MOLD-BOSS-GAP`
  measures the overlap of the ranges `at +- height/2`, so the two must describe the same span.
- A tolerance of one nominal wall for the top faces (the reach of `MOLD-BOSS` joints): far too
  wide for the height; the radius plus the tessellation tolerance (`TOP_TOL`, 0.01 mm) is the
  shape of the boss itself.
- A chamfered test part: no chamfered boss exists in the test data, and making one needs
  SolidCraft, which CI and this lane do not have. The chamfer (a `cone` face) goes through the
  same walk as the round; a part can extend the medallion test when one exists.

**Cost to change.** The walk is local to `find`; a control or a rule that wants the height of
the cylinder alone can take it from the faces again. Changing `TOP_TOL` or the face kinds in
`is_top_face` changes which tops count.
