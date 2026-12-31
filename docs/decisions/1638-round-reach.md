---
issue: 1638
summary: "A ray to a round passes only what the chords of the mesh explain: a facet whose exact surface does not lean, and the way out along the same smooth chain, no deeper than its chords; every other face stops it, in or out"
---

<!-- provenance: decision record for the reach of round faces (CamCraftLabs#1638); our own geometry and measurements. -->
## CamCraftLabs#1638 - What may lie in front of a round that a tool reaches

**Decided.** MACH-UNDERCUT and the setups ask whether a ray from the surface to the tool meets the part. Any face in front stops
it, whether the ray goes into the material there or comes out of it. For a sample on a torus or a sphere whose exact surface is
known (`src/exact_round.rs`), two crossings do not count:

- *Going in*, where the facet leans over the ray and the exact surface at that place does not.
- *Coming out*, through the round that the ray slid into, through a known round or cylinder that this round runs on into without
  a corner (normals within about 1 degree), or through a face that ends at one of these with an outside corner. On the way the
  ray was no deeper under that surface than its own chords are (measured on the mesh, plus 0.001 mm).

A ray that passes in this way needs a second free ray beside it, two chord depths further out. The steep end of a round, within
about 1 degree of upright, needs the free ray too and not only the room for the tool beside it.

*Fallback.* A face whose exact surface is not known, an edge without normals, an open skin: nothing is passed over, as before. A
surface counts as known when the points of its edges lie within 0.001 mm of it and its mesh within 0.3 mm.

**Why.** A check that calls a covered face reached lets a part through that cannot be cut. The first form of this change looked
only at the way in, so a ray that was in the material ran through any thickness of it. `tests/round_sweep.rs` lays 622 rounds of
289 turned parts beside a truth that has no mesh and shares no code with the check, on meshes of 0.1 and 0.01 mm, from the top
and from six sides.

The counts are of cases: a round or a part on one mesh, with one list of directions.

| Rule | Hidden rounds called reached | Setups that do not exist | False undercuts on open rounds |
|---|---|---|---|
| only the way in | 349 | 198 | 4 |
| also the way out, but for the round's own face and any known round | 62 | 17 | 6 |
| this one | 0 | 0 | 4 |

The four are two rounds that start straight under another edge, at exactly the same radius, each with one and with six directions.

**Known limits.** The sweep has neither of these; the numbers are those of a
[review](https://github.com/mkinney/CamCraftLabs/pull/1652#issuecomment-8261166667), on a mesh of 0.1 mm from the top.

- *A wall cut by a ring groove or by a small step* can still give a false "out of reach" at an open foot round (CamCraftLabs#1658).
  The likely cause: the wall is then two cylinder faces, and the upper one is not in the chain of the round. It was so before
  this rule. Joining the faces of one cylinder may let rays run up behind a lip, which is the worse error, so it is not done here.

  | Bore, foot round | Truth | Groove, 2 mm wide and 1 mm deep | Step of 0.03 mm |
  |---|---|---|---|
  | R15, R3 | 0 % | 8 % | 2 % |
  | R25, R3 | 0 % | 7 % | 2 % |
  | R60, R0.5 | 0 % | 12 % | |
  | R60, R0.2 | 0 % | | 8 % |

  Of 100 open parts with a groove, 28 are more than 2 % off on at least one of the meshes 0.1, 0.03 and 0.01 mm.
- *A hidden round of less than 0.1 mm* can count as reached in part: up to 12 % of a foot of R0.03 under a rib of tangent rounds,
  and 33 % of R0.05 under a sharp rib that stands 0.06 mm out of a post of R60.

**Dropped.**

- *Any known round as a way out*: a lip with a rounded edge lets the ray through.
- *A limit on the length of the way through material*: a lip can be thinner than that way.
- *A finer mesh*: the chords get smaller, and a thin lip is still in reach of them; the time grows.
- *Rays against the exact surfaces only*: the reader gives no exact freeform faces and no outlines of faces.

**Cost to change.** One function, `Rounds::free`; the format of the data does not change. A new rule has to pass
`round_hidden.rs`, `round_sweep.rs` and `round_radius.rs` of `machinability-web`.
