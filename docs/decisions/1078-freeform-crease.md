---
issue: 1078
summary: "A curved face is judged at its edge by the circle through its first rows, unless all points of the first ring lie on that circle and the next row leaves it by more than 0.1 per cent of its distance: then a cubic through the four points gives the direction and the radius at the edge"
---

## CamCraftLabs#1078 - a crease into a freeform face whose bend grows is no longer sharp

**Decided.** `sharp::profile` (of CamCraftLabs#1064) keeps the circle through the edge and two
mesh points of the first rows. It now also takes the furthest point of the next ring of triangles.
The circle stays, as on main, unless all three hold:
- every point of the first ring lies on the circle (or on the line, for a face that runs
  straight) to within 0.1 per cent of its distance, so the plane across the edge shows one curve;
- the next point lies at least 1.25 times as far from the edge as the furthest of the first ring;
- it lies off the circle by more than 0.1 per cent of its distance.

Then the face bends unevenly, and the direction and the radius at the edge come from the cubic
through the edge point and three points, fitted in the plane across the edge. The cubic is fitted along the chord to the furthest
point first, then four more times along the direction that the fit before gave, so that the
curve leaves the edge flat in the last frame. `is_sharp` and `radius_across` use the result as
before: an edge is sharp when the triangles and these directions both differ by more than
1.1 degrees.

**Why.** Three points cannot tell a tangent circle from a crease into a face whose bend grows
away from the edge. On z = -0.04x - 0.03x^2 - 0.02x^3 with rows 1 mm apart, the inside crease is
2.29 degrees; the circle through the rows at x = 0, 1 and 2 is tangent to the bottom and reads a
5.87 mm rounding, so main lost both corner checks that main before CamCraftLabs#1075 gave. The row
at x = 3 lies 0.1 mm off that circle. The cubic through the four rows reads the 2.29 degrees. A
rounding of constant radius has its next row on the circle, so the float, the medallion, the
fluted cup and every test of CamCraftLabs#1064 read as before.

The first condition is from the stored parts: on the fluted cup a corner patch (sphere) meets a
torus that is not turned round the edge, so its points, turned into the plane, show no single
curve, and a cubic through them made a tangent edge sharp. With the condition, all 9418 edges of
the 177 stored parts are judged as on main.

**Dropped.**
- Taking the point of the next ring nearest to the plane across the edge: on the cup it lay just
  past the first ring, and the cubic read 63 degrees.
- Judging by the triangles again when the next row leaves the circle: that gives back the crease,
  but also the false corner at a tangent freeform rounding whose bend grows
  (z = -0.03x^2 - 0.02x^3), which the cubic reads as tangent.
- A cubic always, in place of the circle: on a coarse mesh of a true circle it is a little off,
  and the circle is exact there.
- Calling an edge sharp on the true directions alone, when the triangles of the first row show no
  angle: that would add edges that no check had before. A crease that the bend lays flat in the
  first row stays unfound, as on main before CamCraftLabs#1075.

**Cost to change.** One function (`sharp::profile` and its `cubic`) and the tests in
`freeform_crease_tests.rs`; no data format changes.
