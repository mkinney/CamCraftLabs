---
issue: 1078
summary: "A curved face is judged at its edge by the circle through its first rows, unless all points of the first ring lie on that circle and the next row leaves it by more than 0.1 per cent of its distance: then a polynomial through the edge and up to five rows (one degree per row), fitted along the other face, bending one way only and agreeing with the one through all rows but the last, gives the direction and the radius at the edge; through three rows only, a crease that the circle shows stays"
---

## CamCraftLabs#1078 - a crease into a freeform face whose bend grows is no longer sharp

**Decided.** `sharp::profile` (of CamCraftLabs#1064) keeps the circle through the edge and two
mesh points of the first rows. It now also takes the furthest point of the next ring of triangles.
The circle stays, as on main, unless all three hold:
- every point of the first ring lies on the circle (or on the line, for a face that runs
  straight) to within 0.1 per cent of its distance, so the plane across the edge shows one curve;
- the next point lies at least 1.25 times as far from the edge as the furthest of the first ring;
- it lies off the circle by more than 0.1 per cent of its distance.

Then the face bends unevenly, and the direction and the radius at the edge come from the curve
through the edge point and the points of the rows, fitted in the plane across the edge. Its rows
are the half-way and furthest points of the first ring and the furthest point of each next ring,
while each lies at least 1.25 times as far as the one before, up to five points: a cubic through
three, a quartic through four, a quintic through five (one degree per point, exact for a face of
that degree). With four points or more, the curve through all but the furthest must leave the
edge within 0.57 degrees (half the sharp angle) of it; otherwise the furthest row shows a bend
that the nearer ones do not, and the circle stays. `is_sharp` fits it
along the edge's direction on the other face (square to the edge and to that face's true
normal, as main judges it), so a tangent end leaves that line flat and a crease leaves it at its
angle. `radius_across` has no other face: it fits in the frame in which the cubic leaves the
edge flat, found by the secant rule on its angle, to convergence (at most 50 steps); without
convergence the circle stays. The circle also stays when the curve changes its bend between the
edge and the furthest point. An edge is sharp, as before, when the triangles and the true
directions both differ by more than 1.1 degrees. Where a cubic through three rows only replaced
the circle, the true directions also differ when the circles' directions do: the cubic may add a
crease that the circle misses, and never takes away one that it shows.

**Why.** Three points cannot tell a tangent circle from a crease into a face whose bend grows
away from the edge. On z = -0.04x - 0.03x^2 - 0.02x^3 with rows 1 mm apart, the inside crease is
2.29 degrees; the circle through the rows at x = 0, 1 and 2 is tangent to the bottom and reads a
5.87 mm rounding, so main lost both corner checks that main before CamCraftLabs#1075 gave. The row
at x = 3 lies 0.1 mm off that circle. The cubic through the four rows reads the 2.29 degrees. A
rounding of constant radius has its next row on the circle, so the float, the medallion, the
fluted cup and every test of CamCraftLabs#1064 read as before.

The frame and the bend condition are from the review of PR #1079. Refitted four times along
each new direction, the cubic swings round the frame: on z = -0.04x - 0.04x^2 - 0.08x^3 (a
2.29 degree crease) it gave 2.86, 0.43, 1.96 and 0.94 degrees and stopped at a tangent one.
Converged, that frame reads only 1.33 degrees there, and on steep faces with rows 2 mm apart it
lost 44 creases of 1.5 to 3 degrees that main finds (z = -tan(2 deg) x + 0.1x^2 + 0.12x^3 reads
0.65 degrees). Along the other face the cubic of such a face is exact. On
z = -0.04x^2 + 0.015x^3 - 0.005x^4, which starts flat, the cubic through the four rows leans
1.72 degrees along the bottom, but it bends up at the edge and down at the far row: the
fourth-order term of the face, read as a crease. Four points alone cannot
tell that face from a cubic with a crease; a crease reading that needs the face to bend both ways
within three rows is not taken, and the circle (tangent, as on main) stays.

The rows further on and the agreement rule are from the second review of PR #1079. With five
rows, two fourth-order faces fooled the cubic through the first three: on
z = -0.04x - 0.1x^2 - 0.03x^3 + 0.005x^4 (a 2.29 degree crease) it read 0.57 degrees, and on
z = -0.08x^2 + 0.022x^3 - 0.005x^4 (flat at the edge) 1.72 degrees, bending one way only. The
row at x = 4 is in the mesh. The quartic through four rows is exact on both; the cubic through
the first three disagrees with it by more than 0.57 degrees, so the circle (main's reading, right
on both) stays. A face of a degree that the rows do not show can still fool the curve only where
the curves of two degrees agree.

With four rows (three points) there is no second curve, and three points cannot tell a tangent
cubic from a crease into a fourth-order face. A sweep of faces with a larger bend
(z = -tan(crease) x - b x^2 - c x^3 - d x^4 with b up to 0.1, d up to 0.005) found 12 creases of
2 degrees that main finds and the cubic lost, for example z = -tan(2 deg) x + 0.1x^2 + 0.005x^4.
So with three points the crease of the circle stays. The price: with four rows, a tangent end of
a cubic face whose bend grows (z = -0.03x^2 - 0.02x^3) keeps the false corner that main gives it;
with five rows or more the quartic and the cubic agree that it is tangent, and it is.

The first condition is from the stored parts: on the fluted cup a corner patch (sphere) meets a
torus that is not turned round the edge, so its points, turned into the plane, show no single
curve, and a cubic through them made a tangent edge sharp. With the condition, all 9418 edges of
the 177 stored parts are judged as on main.

**Dropped.**
- Taking the point of the next ring nearest to the plane across the edge: on the cup it lay just
  past the first ring, and the cubic read 63 degrees.
- Judging by the triangles again when the next row leaves the circle: that gives back the crease,
  but also the false corner at a tangent freeform rounding whose bend grows
  (z = -0.03x^2 - 0.02x^3) with five rows or more, which the curves read as tangent.
- The cubic alone through three rows: it loses the creases of fourth-order faces above, which
  main finds.
- More plain refits along each new direction: on the swinging case they still go back and forth
  round the frame, slowly, and how many are enough depends on the face.
- The converged flat frame for `is_sharp` too: it loses the steep creases above.
- The curve through all rows alone, without the agreement rule: exact on both faces of the second
  review, but a face of one degree more fools it as the cubic was fooled, with nothing to check
  it against; with the rule, it stays on main's circle there.
- A cubic always, in place of the circle: on a coarse mesh of a true circle it is a little off,
  and the circle is exact there.
- Calling an edge sharp on the true directions alone, when the triangles of the first row show no
  angle: that would add edges that no check had before. A crease that the bend lays flat in the
  first row stays unfound, as on main before CamCraftLabs#1075.

**Cost to change.** `sharp::profile`, `sharp_cubic.rs` and the tests in
`freeform_crease_tests.rs`; no data format changes.
