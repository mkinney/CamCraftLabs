//! Half a ball on its flat side with an upright hole beside its top point, and loose balls and
//! lenses, as STEP text (CamCraftLabs#1617). The rim on the ball is a B-spline, as for
//! [`super::sloped`]. Our own code; the entities are those of ISO 10303-42.

use super::sloped::{Along, angles};
use super::{P, Step, X, Y, Z};

/// Half a ball about the origin, over z = 0, with its seam on the side of +X.
#[derive(Debug, Clone, Copy)]
pub struct Dome {
    pub ball: f64,
    /// The radius of the hole.
    pub r: f64,
    /// Its middle: this far from the top point, at this angle from the seam (radians).
    pub off: f64,
    pub at: f64,
    pub along: Along,
}

const DOWN: P = [0.0, 0.0, -1.0];
/// The axis of a seam that goes up on the side of +X.
const SEAM: P = [0.0, -1.0, 0.0];

impl Dome {
    fn middle(&self, z: f64) -> P {
        [self.off * self.at.cos(), self.off * self.at.sin(), z]
    }

    /// The edge of the hole at the height `high` with its slopes along x and y, and where it starts.
    fn rim(&self, s: &mut Step, high: impl Fn(f64, f64) -> [f64; 3]) -> ((usize, P), usize) {
        let [cx, cy, _] = self.middle(0.0);
        let on = |t: f64| {
            let (sin, cos) = t.sin_cos();
            let (x, y) = (cx + self.r * cos, cy + self.r * sin);
            let ([z, by_x, by_y], dx, dy) = (high(x, y), -self.r * sin, self.r * cos);
            ([x, y, z], [dx, dy, by_x * dx + by_y * dy])
        };
        let speed = |t: f64| on(t).1.iter().map(|x| x * x).sum::<f64>().sqrt();
        let of = |(t, dt): (f64, f64)| (on(t).0, on(t).1.map(|x| x * dt));
        let points: Vec<(P, P)> = angles(speed, self.along).into_iter().map(of).collect();
        let start = s.vertex(points[0].0);
        (start, s.smooth_ring(start, &points))
    }

    /// The level edge of the hole at the height `z`.
    fn ring(&self, s: &mut Step, z: f64) -> ((usize, P), usize) {
        let o = self.middle(z);
        let v = s.vertex([o[0] + self.r, o[1], z]);
        (v, s.arc(v, v, o, Z, X, self.r))
    }

    /// The part with the hole right through. The wall of the hole is face 0.
    pub fn text(&self) -> String {
        let mut s = Step::new();
        let low = self.ring(&mut s, 0.0);
        let high = self.rim(&mut s, |x, y| {
            let z = (self.ball * self.ball - x * x - y * y).sqrt();
            [z, -x / z, -y / z]
        });
        let mut faces = vec![self.wall(&mut s, [low, high])];
        faces.extend(self.skin(&mut s, low.1, Some(high.1), None));
        s.text(&faces)
    }

    /// The same with a counterbore of the radius `wide` that goes `deep` under the lowest point of its
    /// own rim.
    pub fn counterbored(&self, wide: f64, deep: f64) -> String {
        let mut s = Step::new();
        let over = Dome { r: wide, ..*self };
        let floor = (self.ball.powi(2) - (self.off + wide).powi(2)).sqrt() - deep;
        let (low, step) = (self.ring(&mut s, 0.0), self.ring(&mut s, floor));
        let (foot, high) = (
            over.ring(&mut s, floor),
            over.rim(&mut s, |x, y| {
                let z = (self.ball * self.ball - x * x - y * y).sqrt();
                [z, -x / z, -y / z]
            }),
        );
        let mut faces = vec![self.wall(&mut s, [low, step])];
        faces.push(over.wall(&mut s, [foot, high]));
        let ledge = s.plane(self.middle(floor), Z, X);
        let round: [&[(usize, bool)]; 2] = [&[(foot.1, true)], &[(step.1, false)]];
        faces.push(s.face_with_holes(ledge, true, &round));
        faces.extend(self.skin(&mut s, low.1, Some(high.1), None));
        s.text(&faces)
    }

    /// The hole in a round bar whose upper end is a hollow bowl of the radius `ball`, beside the
    /// lowest point of the bowl.
    pub fn bowl(&self) -> String {
        let (mut s, ball) = (Step::new(), self.ball);
        let (wide, foot) = (0.97 * ball, -ball - 10.0);
        let edge = -(ball * ball - wide * wide).sqrt();
        let low = self.ring(&mut s, foot);
        let high = self.rim(&mut s, |x, y| {
            let z = (ball * ball - x * x - y * y).sqrt();
            [-z, x / z, y / z]
        });
        let mut faces = vec![self.wall(&mut s, [low, high])];
        let ends = [foot, edge].map(|z| {
            let v = s.vertex([wide, 0.0, z]);
            (v, s.arc(v, v, [0.0, 0.0, z], Z, X, wide))
        });
        let [(a, under), (b, over)] = ends;
        let (seam, wall) = (s.line(a, b), s.cylinder([0.0; 3], Z, X, wide));
        let round = [(under, true), (seam, true), (over, false), (seam, false)];
        faces.push(s.face(wall, true, &round));
        let bottom = s.vertex([0.0, 0.0, -ball]);
        let side = s.arc(b, bottom, [0.0; 3], Y, X, ball);
        let skin = s.ball_surface([0.0; 3], ball);
        let round: [&[(usize, bool)]; 2] = [
            &[(over, true), (side, true), (side, false)],
            &[(high.1, false)],
        ];
        faces.push(s.face_with_holes(skin, false, &round));
        let floor = s.plane([0.0, 0.0, foot], DOWN, X);
        let round: [&[(usize, bool)]; 2] = [&[(under, false)], &[(low.1, true)]];
        faces.push(s.face_with_holes(floor, true, &round));
        s.text(&faces)
    }

    /// The same hole in a cone with the same foot that falls by `steep` for each mm from its tip.
    pub fn on_cone(&self, steep: f64) -> String {
        let mut s = Step::new();
        let low = self.ring(&mut s, 0.0);
        let high = self.rim(&mut s, |x, y| {
            let far = x.hypot(y);
            [
                steep * (self.ball - far),
                -steep * x / far,
                -steep * y / far,
            ]
        });
        let mut faces = vec![self.wall(&mut s, [low, high])];
        faces.extend(self.skin(&mut s, low.1, Some(high.1), Some(steep)));
        s.text(&faces)
    }

    /// The hole in a square block whose top is a B-spline surface that bends at its top point as
    /// the ball does: z = 30 - (x^2 + y^2) / (2 ball), which a patch of degree 2 is exactly.
    pub fn freeform(&self) -> String {
        let (mut s, half) = (Step::new(), 1.2 * self.ball);
        let k = 0.5 / self.ball;
        let low = self.ring(&mut s, 0.0);
        let high = self.rim(&mut s, |x, y| {
            [30.0 - k * (x * x + y * y), -2.0 * k * x, -2.0 * k * y]
        });
        let mut faces = vec![self.wall(&mut s, [low, high])];
        // The poles of -k x^2 from -half to half.
        let (at, up) = (
            [-half, 0.0, half],
            [-1.0, 1.0, -1.0].map(|q| q * k * half * half),
        );
        let pole = |i: usize, j: usize| [at[i], at[j], 30.0 + up[i] + up[j]];
        let rows = [0, 1, 2].map(|i| [0, 1, 2].map(|j| pole(i, j)).to_vec());
        let skin = s.bspline((2, 2), &rows, None);
        let corners = [(0, 0), (2, 0), (2, 2), (0, 2)];
        let middles = [(1, 0), (2, 1), (1, 2), (0, 1)];
        let over = corners.map(|(i, j)| s.vertex(pole(i, j)));
        let under = corners.map(|(i, j)| s.vertex([at[i], at[j], 0.0]));
        let next = |i: usize| (i + 1) % 4;
        let above = [0, 1, 2, 3].map(|i| {
            let (a, b, (m, n)) = (over[i], over[next(i)], middles[i]);
            s.bspline_edge(a, b, 2, &[a.1, pole(m, n), b.1])
        });
        let below = [0, 1, 2, 3].map(|i| s.line(under[i], under[next(i)]));
        let up = [0, 1, 2, 3].map(|i| s.line(under[i], over[i]));
        let outer = above.map(|e| (e, true));
        faces.push(s.face_with_holes(skin, true, &[&outer, &[(high.1, false)]]));
        let floor = s.plane([0.0; 3], DOWN, X);
        let outer = [3, 2, 1, 0].map(|i| (below[i], false));
        faces.push(s.face_with_holes(floor, true, &[&outer, &[(low.1, true)]]));
        for (i, n) in [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]]
            .into_iter()
            .enumerate()
        {
            let side = s.plane(under[i].1, n, Z);
            let around = [
                (below[i], true),
                (up[next(i)], true),
                (above[i], false),
                (up[i], false),
            ];
            faces.push(s.face(side, true, &around));
        }
        s.text(&faces)
    }

    /// The same with a hole from below that ends flat, `web` under the lowest point of the ball
    /// over it.
    pub fn with_web(&self, web: f64) -> String {
        let mut s = Step::new();
        let end = (self.ball.powi(2) - (self.off + self.r).powi(2)).sqrt() - web;
        let (low, high) = (self.ring(&mut s, 0.0), self.ring(&mut s, end));
        let mut faces = vec![self.wall(&mut s, [low, high])];
        let lid = s.plane(self.middle(end), DOWN, X);
        faces.push(s.face(lid, true, &[(high.1, false)]));
        faces.extend(self.skin(&mut s, low.1, None, None));
        s.text(&faces)
    }

    /// The wall of the hole between its lower and its upper edge, each with its start.
    fn wall(&self, s: &mut Step, [(a, low), (b, high)]: [((usize, P), usize); 2]) -> usize {
        let seam = s.line(a, b);
        let wall = s.cylinder(self.middle(0.0), Z, X, self.r);
        let around = [(seam, true), (high, true), (seam, false), (low, false)];
        s.face(wall, false, &around)
    }

    /// The round side, with the edge `high` of a hole in it, and the flat one; for a cone with how
    /// much it falls for each mm.
    fn skin(&self, s: &mut Step, low: usize, high: Option<usize>, cone: Option<f64>) -> [usize; 2] {
        let foot = s.vertex([self.ball, 0.0, 0.0]);
        let top = s.vertex([0.0, 0.0, self.ball * cone.unwrap_or(1.0)]);
        let round = s.arc(foot, foot, [0.0; 3], Z, X, self.ball);
        let (side, skin) = match cone {
            Some(steep) => (
                s.line(foot, top),
                s.cone([0.0; 3], DOWN, X, self.ball, (1.0 / steep).atan()),
            ),
            None => (
                s.arc(foot, top, [0.0; 3], SEAM, X, self.ball),
                s.ball_surface([0.0; 3], self.ball),
            ),
        };
        let outer = [(round, true), (side, true), (side, false)];
        let hole = high.map(|e| [(e, false)]);
        let mut loops: Vec<&[(usize, bool)]> = vec![&outer];
        loops.extend(hole.iter().map(|l| &l[..]));
        let skin = s.face_with_holes(skin, true, &loops);
        let floor = s.plane([0.0; 3], DOWN, X);
        let floor = s.face_with_holes(floor, true, &[&[(round, false)], &[(low, true)]]);
        [skin, floor]
    }
}

/// A block 30 x 30 x 30 round its axis, with a hole of the radius `r` from below up to 15 mm that
/// closes in a part of a ball of the radius `ball` about its axis up to the radius `open`, which goes
/// on to the top. The wall of the hole is face 0, and its upper edge is one of the ball.
pub fn ceiling(r: f64, ball: f64, open: f64) -> String {
    let mut s = Step::new();
    let half = |r: f64| (ball * ball - r * r).sqrt();
    let middle = [0.0, 0.0, 15.0 - half(r)];
    let ring = |s: &mut Step, r: f64, z: f64| {
        let v = s.vertex([r, 0.0, z]);
        (v, s.arc(v, v, [0.0, 0.0, z], Z, X, r))
    };
    let bore =
        |s: &mut Step, r: f64, [(a, low), (b, high)]: [((usize, P), usize); 2], out: bool| {
            let (seam, wall) = (s.line(a, b), s.cylinder([0.0; 3], Z, X, r));
            let mut around = [(low, true), (seam, true), (high, false), (seam, false)];
            if !out {
                around = [(seam, true), (high, true), (seam, false), (low, false)];
            }
            s.face(wall, out, &around)
        };
    let (foot, edge) = (ring(&mut s, r, 0.0), ring(&mut s, r, 15.0));
    let neck = ring(&mut s, open, middle[2] + half(open));
    let mouth = ring(&mut s, open, 30.0);
    let (under, over) = (ring(&mut s, 15.0, 0.0), ring(&mut s, 15.0, 30.0));
    let mut faces = vec![bore(&mut s, r, [foot, edge], false)];
    let seam = s.arc(edge.0, neck.0, middle, SEAM, X, ball);
    let skin = s.ball_surface(middle, ball);
    let around = [(seam, true), (neck.1, true), (seam, false), (edge.1, false)];
    faces.push(s.face(skin, false, &around));
    faces.push(bore(&mut s, open, [neck, mouth], false));
    faces.push(bore(&mut s, 15.0, [under, over], true));
    let (floor, top) = (s.plane([0.0; 3], DOWN, X), s.plane([0.0, 0.0, 30.0], Z, X));
    faces.push(s.face_with_holes(floor, true, &[&[(under.1, false)], &[(foot.1, true)]]));
    faces.push(s.face_with_holes(top, true, &[&[(over.1, true)], &[(mouth.1, false)]]));
    s.text(&faces)
}

/// A whole ball of the radius `r` about `o`.
pub(super) fn ball(s: &mut Step, o: P, r: f64) -> Vec<usize> {
    let low = s.vertex([o[0], o[1], o[2] - r]);
    let high = s.vertex([o[0], o[1], o[2] + r]);
    let seam = s.arc(low, high, o, SEAM, DOWN, r);
    let skin = s.ball_surface(o, r);
    vec![s.face(skin, true, &[(seam, true), (seam, false)])]
}

/// A lens of two equal caps of a ball of the radius `r` that meet on a level circle of the radius
/// `wide` about `o`.
pub(super) fn lens(s: &mut Step, o: P, wide: f64, r: f64) -> Vec<usize> {
    let half = (r * r - wide * wide).sqrt();
    let rim = s.vertex([o[0] + wide, o[1], o[2]]);
    let round = s.arc(rim, rim, o, Z, X, wide);
    let mut cap = |up: f64| {
        let middle = [o[0], o[1], o[2] - up * half];
        let top = s.vertex([o[0], o[1], middle[2] + up * r]);
        let side = s.arc(rim, top, middle, [0.0, -up, 0.0], X, r);
        let skin = s.ball_surface(middle, r);
        s.face(
            skin,
            true,
            &[(round, up > 0.0), (side, true), (side, false)],
        )
    };
    vec![cap(1.0), cap(-1.0)]
}
