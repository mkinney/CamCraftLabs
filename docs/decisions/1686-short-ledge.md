---
issue: 1686
summary: "MACH-HOLE-EDGE: a short ledge where a hole runs into a groove that is open to the same face is a note without points, only when its shape proves it; in every other case the thin wall stays a fault"
---

<!-- provenance: decision record for CamCraftLabs#1686; our own text and geometry. -->
## CamCraftLabs#1686 - A short ledge where a hole meets a groove

**Decided by the owner** ([CamCraftLabs#1686](https://github.com/mkinney/CamCraftLabs/issues/1686)): such a ledge is a
note, not a fault, and does not change the verdict or the score. The rule is about the shape, not about a name.

**Decided here: which ledge.** The wall is the one that CamCraftLabs#1618 measures, and the note gives its thickness. It is a
note when all of these hold (`hole_ledge.rs`). When one fails, or cannot be told, the wall stays a fault:

1. The face is flat and square to the hole, within 0.81 degrees (the same "square" as in the rest of the check).
2. The hole ends under that face, 2.5 mm under it or less, measured along the hole at the place nearest to the face. No
   other part of the hole comes as near to it.
3. Each face that the end of the hole meets, and each one up to 2.5 mm past the ledge, is a side of a groove that goes up
   to the plane of the face. No side hangs over the groove, by more than 0.6 degrees. The exact surface tells this: a
   flat triangle of the mesh can hide an overhang of 5 degrees. A side that is a free surface is never sure.
4. The groove is open to that plane on both sides of the hole, with a straight edge on each.

The ledge hides nothing: the search goes on after it, and the thinnest other wall of the hole has its finding too.

**By hand** (`crates/machinability-web/tests/hole_ledges.rs`, in mm; but for 1 and the height, in inches too). A hole of radius r
in the middle of a round groove of radius R, its axis c under the face, ends h = c + sqrt(R² - r²) under the face, and
the shortest way to the face that does not cross the groove is h R / r.

| limit | note | fault |
|---|---|---|
| 1, square | the face leans 0.7 degrees | 0.9 degrees |
| 2, height | R 6, r 5.46: h = 2.488 | r 5.45: h = 2.510 |
| 3, overhang | R 1.2, r 1, c = -0.1: the sides open up | c = 0.1: they lean in by 4.8 degrees |
| 3, what is near | R 1.2, r 1 (h = 0.663), part 3.20 high: the far mouth is 2.54 past the ledge | 3.12 high: 2.46 |
| 4, both sides | the same face left and right of the groove | the right side stands 3 mm higher |
| a wall along the whole depth | | 0.9 mm between the hole and a groove 12 mm deep, beside a ledge of 0.80: the note and the fault |

**Why.** 2.5 mm is the largest "small edge break" of CamCraftLabs#1618, with its source (GOST 10948-64) in
[that decision](1618-not-measured.md); this adds no number of its own. With the default `min_wall` of 1 mm a told ledge is
always lower than 1 mm, so this limit counts only for a larger `min_wall`. At such a ledge the material gets thicker in
each direction from the edge of the groove: the hole stands square to the face, and the side of the groove opens up.

**What stays a fault, though a person may call it a ledge:** a leaning hole, a hole into the flat bottom of a groove, a groove
in the floor of a round pocket, a groove with sides of a free surface, and a plate that is thinner than the ledge and 2.5 mm.

**What the note does not promise.** When another wall of the hole is thinner than the ledge, only that wall is told, as
before. The thickness is read past the flat triangles of the groove: in the tests it is up to 0.06 mm too small or 0.1 mm
too large. A ledge beside a large face can have no word at all (the limit of 1/16 of a triangle in CamCraftLabs#1618).

**Points.** A finding with 0 points of its own no longer replaces the points of the other findings of its rule
(`scoring.rs`). Without this a note beside a real thin wall would have made that wall free.

**Dropped.** The name of the hole or the file: the issue rules it out. A limit as a share of `min_wall` or of the hole: no source for
the number. Leaving the ledge out without a word: it is real, and the owner asked for a note with its thickness.

**Cost to change.** The height is `LARGEST` in `hole_break.rs`, shared with the edge break. Each other limit is one line of
`is_ledge`.
