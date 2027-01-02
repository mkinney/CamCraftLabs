//! A round block with an upright bore that has something of each face kind in it, and a loose box
//! with a round B-spline side, as STEP text (CamCraftLabs#1617). Our own code; the entities are those
//! of ISO 10303-42.

use super::lids::Lid;
use super::{P, Step, X, Z};

const DOWN: P = [0.0, 0.0, -1.0];
/// The axis of a seam on the side of +X that goes up from the outside of a round.
const SEAM: P = [0.0, -1.0, 0.0];
/// The height of the block, and its radius.
pub const TALL: f64 = 20.0;
const WIDE: f64 = 20.0;

/// How the side of the bore goes up to the next point.
#[derive(Debug, Clone, Copy)]
pub enum Side {
    /// Straight: a cylinder, a cone, or a flat ring where both points have one height.
    Straight,
    /// A round of this radius that bulges to the axis: a part of a torus.
    Throat(f64),
    /// A hollow part of a ball of this radius about the axis that closes upward.
    Ball(f64),
    /// A hollow part of a ball of this radius about the axis that opens upward.
    Dish(f64),
}

/// An edge of the bore: where its seam point is, and the circle.
type Ring = ((usize, P), usize);

fn ring(s: &mut Step, r: f64, z: f64) -> Ring {
    let v = s.vertex([r, 0.0, z]);
    (v, s.arc(v, v, [0.0, 0.0, z], Z, X, r))
}

/// The face from the edge `low` up to the edge `high`.
fn side(s: &mut Step, by: Side, (a, low): Ring, (b, high): Ring) -> usize {
    let ((r0, z0), (r1, z1)) = ((a.1[0], a.1[2]), (b.1[0], b.1[2]));
    let (foot, around) = ([0.0, 0.0, z0], |seam| {
        [(seam, true), (high, true), (seam, false), (low, false)]
    });
    match by {
        Side::Straight if z0 == z1 => {
            let up = r1 > r0;
            let plane = s.plane(foot, if up { Z } else { DOWN }, X);
            let (outer, inner) = if up { (high, low) } else { (low, high) };
            s.face_with_holes(plane, true, &[&[(outer, up)], &[(inner, !up)]])
        }
        Side::Straight => {
            let (seam, half) = (s.line(a, b), ((r1 - r0).abs() / (z1 - z0)).atan());
            let wall = if r0 == r1 {
                s.cylinder(foot, Z, X, r0)
            } else {
                s.cone(foot, if r1 > r0 { Z } else { DOWN }, X, r0, half)
            };
            s.face(wall, false, &around(seam))
        }
        Side::Throat(tube) => {
            // The middle of the tube is as far from both points.
            let (dr, dz) = (r1 - r0, z1 - z0);
            let half = dr.hypot(dz) / 2.0;
            let out = (tube * tube - half * half).sqrt() / (2.0 * half);
            let (c, z) = ((r0 + r1) / 2.0 + out * dz, (z0 + z1) / 2.0 - out * dr);
            // The side to the axis goes counter-clockwise from the upper circle to the lower one.
            let seam = s.arc(b, a, [c, 0.0, z], SEAM, X, tube);
            let wall = s.torus([0.0, 0.0, z], Z, X, c, tube);
            let round = [(high, true), (seam, true), (low, false), (seam, false)];
            s.face(wall, true, &round)
        }
        Side::Ball(ball) | Side::Dish(ball) => {
            let half = (ball * ball - r0 * r0).sqrt();
            let up = if matches!(by, Side::Dish(_)) {
                half
            } else {
                -half
            };
            let middle = [0.0, 0.0, z0 + up];
            let seam = s.arc(a, b, middle, SEAM, X, ball);
            let wall = s.ball_surface(middle, ball);
            s.face(wall, false, &around(seam))
        }
    }
}

/// The block with a bore through (radius, height) points from height 0 up to [`TALL`], each with the
/// way to the next one. Face 0 is the lowest side.
pub fn bore(line: &[(f64, f64, Side)]) -> String {
    let mut s = Step::new();
    let rings: Vec<Ring> = line.iter().map(|(r, z, _)| ring(&mut s, *r, *z)).collect();
    let steps = rings.windows(2).zip(line);
    let steps: Vec<(Ring, Ring, Side)> = steps.map(|(w, l)| (w[0], w[1], l.2)).collect();
    let mut faces: Vec<usize> = steps
        .into_iter()
        .map(|(a, b, by)| side(&mut s, by, a, b))
        .collect();
    let (under, over) = (ring(&mut s, WIDE, 0.0), ring(&mut s, WIDE, TALL));
    let (seam, wall) = (s.line(under.0, over.0), s.cylinder([0.0; 3], Z, X, WIDE));
    let round = [
        (under.1, true),
        (seam, true),
        (over.1, false),
        (seam, false),
    ];
    faces.push(s.face(wall, true, &round));
    let (foot, mouth) = (rings[0].1, rings[rings.len() - 1].1);
    let (floor, top) = (s.plane([0.0; 3], DOWN, X), s.plane([0.0, 0.0, TALL], Z, X));
    faces.push(s.face_with_holes(floor, true, &[&[(under.1, false)], &[(foot, true)]]));
    faces.push(s.face_with_holes(top, true, &[&[(over.1, true)], &[(mouth, false)]]));
    s.text(&faces)
}

/// A bore of the radius `r` with a rounded throat in its middle that leaves `near` free: a torus of
/// the tube radius `tube` about the same axis.
pub fn throat(r: f64, near: f64, tube: f64) -> String {
    let c = near + tube;
    let h = (tube * tube - (c - r) * (c - r)).sqrt();
    let z = TALL / 2.0;
    bore(&[
        (r, 0.0, Side::Straight),
        (r, z - h, Side::Throat(tube)),
        (r, z + h, Side::Straight),
        (r, TALL, Side::Straight),
    ])
}

/// The thickness of the box.
const THICK: f64 = 2.0;

impl Lid {
    /// The faces of [`super::lids::Shape::Bulge`], from the height `z` up.
    pub(super) fn bulge(&self, s: &mut Step, z: f64, size: (f64, f64, f64)) -> Vec<usize> {
        let (wide, deep, out) = size;
        let (a, b, w) = (self.near + out, self.near + out + deep, wide / 2.0);
        // The pole in the middle stands twice as far out as the curve.
        let corners = [(b, -w), (b, w), (a, w), (a, -w)];
        let pole = |z: f64| self.at(self.near - out, 0.0, z);
        let levels = [z, z + THICK].map(|z| corners.map(|(o, t)| s.vertex(self.at(o, t, z))));
        let [low, high] = levels;
        let mut rim = |v: [(usize, P); 4], z: f64| {
            let round = s.bspline_edge(v[2], v[3], 2, &[v[2].1, pole(z), v[3].1]);
            [
                s.line(v[0], v[1]),
                s.line(v[1], v[2]),
                round,
                s.line(v[3], v[0]),
            ]
        };
        let (under, over) = (rim(low, z), rim(high, z + THICK));
        let up = [0, 1, 2, 3].map(|i| s.line(low[i], high[i]));
        let ways = [(1.0, 0.0), (0.0, 1.0), (0.0, 0.0), (0.0, -1.0)];
        let mut faces = Vec::new();
        for (i, (o, t)) in ways.into_iter().enumerate() {
            let j = (i + 1) % 4;
            let wall = if i == 2 {
                // u goes round, v up: the normal points to the axis.
                let rows = [low[2].1, pole(z), low[3].1].map(|p| vec![p, [p[0], p[1], z + THICK]]);
                s.bspline((2, 1), &rows, None)
            } else {
                s.plane(low[i].1, self.way(o, t), Z)
            };
            let round = [
                (under[i], true),
                (up[j], true),
                (over[i], false),
                (up[i], false),
            ];
            faces.push(s.face(wall, true, &round));
        }
        let (floor, top) = (s.plane(low[0].1, DOWN, X), s.plane(high[0].1, Z, X));
        faces.push(s.face(floor, true, &[3, 2, 1, 0].map(|i| (under[i], false))));
        faces.push(s.face(top, true, &over.map(|e| (e, true))));
        faces
    }
}
