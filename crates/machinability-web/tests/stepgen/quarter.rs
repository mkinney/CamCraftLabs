//! A quarter cylinder whose round face is an exact rational B-spline (weights 1, sqrt(2)/2, 1), for the
//! B-spline face tests (CamCraftLabs#258); moved out of mod.rs. Our own code.

use super::{Step, X, Y, Z};
use std::f64::consts::FRAC_1_SQRT_2;

/// A quarter cylinder: radius 10 round the y axis, x >= 0 and z >= 0, 20 long; its round face is
/// a rational B-spline. Volume 500 pi; round face area 100 pi.
pub fn rational_quarter_cylinder() -> String {
    let mut s = Step::new();
    let r = 10.0;
    let (o0, a0, c0) = (
        s.vertex([0.0, 0.0, 0.0]),
        s.vertex([r, 0.0, 0.0]),
        s.vertex([0.0, 0.0, r]),
    );
    let (o1, a1, c1) = (
        s.vertex([0.0, 20.0, 0.0]),
        s.vertex([r, 20.0, 0.0]),
        s.vertex([0.0, 20.0, r]),
    );
    let ny = [0.0, -1.0, 0.0];
    let arc0 = s.arc(a0, c0, [0.0; 3], ny, X, r);
    let arc1 = s.arc(a1, c1, [0.0, 20.0, 0.0], ny, X, r);
    let (oa0, oc0) = (s.line(o0, a0), s.line(o0, c0));
    let (oa1, oc1) = (s.line(o1, a1), s.line(o1, c1));
    let (oo, aa, cc) = (s.line(o0, o1), s.line(a0, a1), s.line(c0, c1));
    let w = FRAC_1_SQRT_2;
    let rows = vec![
        vec![[r, 0.0, 0.0], [r, 20.0, 0.0]],
        vec![[r, 0.0, r], [r, 20.0, r]],
        vec![[0.0, 0.0, r], [0.0, 20.0, r]],
    ];
    let weights = vec![vec![1.0, 1.0], vec![w, w], vec![1.0, 1.0]];
    let round = s.bspline((2, 1), &rows, Some(&weights));
    // The surface normal (d/du x d/dv) points to the axis: the face is reversed.
    let mut faces = vec![s.face(
        round,
        false,
        &[(aa, true), (arc1, true), (cc, false), (arc0, false)],
    )];
    let p = s.plane([0.0; 3], ny, X);
    faces.push(s.face(p, true, &[(oa0, true), (arc0, true), (oc0, false)]));
    let p = s.plane([0.0, 20.0, 0.0], Y, X);
    faces.push(s.face(p, true, &[(oc1, true), (arc1, false), (oa1, false)]));
    let p = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    faces.push(s.face(
        p,
        true,
        &[(oo, true), (oa1, true), (aa, false), (oa0, false)],
    ));
    let p = s.plane([0.0; 3], [-1.0, 0.0, 0.0], Z);
    faces.push(s.face(
        p,
        true,
        &[(oc0, true), (cc, true), (oc1, false), (oo, false)],
    ));
    s.text(&faces)
}
