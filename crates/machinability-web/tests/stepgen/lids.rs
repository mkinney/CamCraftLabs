//! Loose bodies over the hole of [`super::mouths`] that come to a known distance from its axis, as
//! STEP text (CamCraftLabs#1617). Our own code; the entities are those of ISO 10303-42.

use super::domes;
use super::leaning::Leaning;
use super::mouths::MID;
use super::{P, Step, X, Z};

#[derive(Debug, Clone, Copy)]
pub enum Shape {
    /// An upright box: how wide its near side is, and how deep it goes away from the axis.
    Box(f64, f64),
    /// An upright pin of this radius.
    Pin(f64),
    /// An upright cone of this radius at its wide end, half of it at the other: that is the upper end
    /// when true.
    Plug(f64, bool),
    /// A round bar of this radius that lies across.
    Rod(f64),
    /// A round plate with a hole of this radius that lies beside the axis: the rim of that hole
    /// comes near.
    Collar(f64),
    /// The same plate with a hole that is a cone: of the first radius below and the second, a larger
    /// one, above. The lower rim comes near.
    Flare(f64, f64),
    /// The piece of a disc of this radius about the axis that a straight side cuts off. The side
    /// leans: its lower edge is this much further out. The flat faces are written as B-spline
    /// surfaces when true.
    Piece(f64, f64, bool),
    /// An upright box, as wide and as deep as [`Shape::Box`], whose near side is a B-spline surface
    /// that bulges to the axis: the middle of it is this much nearer than its two ends.
    Bulge(f64, f64, f64),
    /// A whole ring (torus) about the axis, its tube of this radius: `near` is free inside it.
    Ring(f64),
    /// The same ring in two faces that meet at these two angles round the tube, in degrees: 0 is
    /// the outside of the ring, 90 its top. The second is the larger one, by less than 360.
    Strips(f64, [f64; 2]),
    /// A whole ring of [`super::leaning`]; `near` is how far its middle lies beside the axis.
    Leaning(Leaning),
    /// A whole ball of this radius.
    Ball(f64),
    /// A lens of this radius: two caps of a ball of the second radius, a larger one.
    Lens(f64, f64),
}

/// A body whose nearest point is `near` from the axis of the hole, in the direction `turn`
/// (radians). A box, a piece and a rod with a `near` below 0 lie over the axis.
#[derive(Debug, Clone, Copy)]
pub struct Lid {
    pub shape: Shape,
    pub near: f64,
    pub turn: f64,
}

/// The thickness of the flat ones.
const THICK: f64 = 2.0;

impl Lid {
    /// The point `out` from the axis in the direction of the lid, and `beside` to the left of it.
    pub(super) fn at(&self, out: f64, beside: f64, z: f64) -> P {
        let (sin, cos) = self.turn.sin_cos();
        let (x, y) = (out * cos - beside * sin, out * sin + beside * cos);
        [MID + x, MID + y, z]
    }

    /// The direction `out` and `beside` make.
    pub(super) fn way(&self, out: f64, beside: f64) -> P {
        let (sin, cos) = self.turn.sin_cos();
        [out * cos - beside * sin, out * sin + beside * cos, 0.0]
    }

    /// Its faces, from the height `z` up.
    pub(super) fn faces(&self, s: &mut Step, z: f64) -> Vec<usize> {
        match self.shape {
            Shape::Box(wide, deep) => {
                let (a, b, w) = (self.near, self.near + deep, wide / 2.0);
                self.prism(s, z, &[(a, -w), (b, -w), (b, w), (a, w)])
            }
            Shape::Bulge(wide, deep, out) => self.bulge(s, z, (wide, deep, out)),
            Shape::Pin(r) => {
                let middle = self.at(self.near + r, 0.0, z);
                let (low, high, wall) = tube(s, middle, Z, r, THICK, true);
                caps(s, middle, &[(low, high)], wall)
            }
            Shape::Plug(r, up) => {
                let middle = self.at(self.near + r, 0.0, z);
                let top = [middle[0], middle[1], z + THICK];
                let (r_low, r_high) = if up { (r, r / 2.0) } else { (r / 2.0, r) };
                let (a, b) = (
                    s.vertex([middle[0] + r_low, middle[1], z]),
                    s.vertex([top[0] + r_high, top[1], top[2]]),
                );
                let (low, high) = (
                    s.arc(a, a, middle, Z, X, r_low),
                    s.arc(b, b, top, Z, X, r_high),
                );
                let half = (r / 2.0 / THICK).atan();
                let side = if up {
                    s.cone(top, [0.0, 0.0, -1.0], X, r_high, half)
                } else {
                    s.cone(middle, Z, X, r_low, half)
                };
                let seam = s.line(a, b);
                let round = [(low, true), (seam, true), (high, false), (seam, false)];
                let wall = s.face(side, true, &round);
                caps(s, middle, &[(low, high)], wall)
            }
            Shape::Collar(r) => {
                let middle = self.at(self.near - r, 0.0, z);
                let (low, high, wall) = tube(s, middle, Z, r + 4.0, THICK, true);
                let (low_in, high_in, inner) = tube(s, middle, Z, r, THICK, false);
                let mut all = caps(s, middle, &[(low, high), (low_in, high_in)], wall);
                all.push(inner);
                all
            }
            Shape::Flare(below, above) => {
                let middle = self.at(self.near - below, 0.0, z);
                let over = [middle[0], middle[1], z + THICK];
                let (low, high, wall) = tube(s, middle, Z, above + 4.0, THICK, true);
                let a = s.vertex([middle[0] + below, middle[1], z]);
                let b = s.vertex([over[0] + above, over[1], over[2]]);
                let low_in = s.arc(a, a, middle, Z, X, below);
                let high_in = s.arc(b, b, over, Z, X, above);
                let side = s.cone(middle, Z, X, below, ((above - below) / THICK).atan());
                let seam = s.line(a, b);
                let round = [
                    (seam, true),
                    (high_in, true),
                    (seam, false),
                    (low_in, false),
                ];
                let inner = s.face(side, false, &round);
                let mut all = caps(s, middle, &[(low, high), (low_in, high_in)], wall);
                all.push(inner);
                all
            }
            Shape::Rod(r) => {
                let long = 12.0;
                let start = self.at(self.near + r, -long, z + r);
                let axis = self.way(0.0, 1.0);
                let (low, high, wall) = tube(s, start, axis, r, 2.0 * long, true);
                let end = self.at(self.near + r, long, z + r);
                let back = s.plane(start, axis.map(|x| -x), Z);
                let front = s.plane(end, axis, Z);
                vec![
                    wall,
                    s.face(back, true, &[(low, false)]),
                    s.face(front, true, &[(high, true)]),
                ]
            }
            Shape::Piece(r, lean, spline) => self.piece(s, z, (r, lean), spline),
            Shape::Leaning(ring) => ring.faces(s, self.near, z),
            Shape::Ball(r) => domes::ball(s, self.at(self.near + r, 0.0, z + r), r),
            Shape::Lens(wide, r) => {
                let up = r - (r * r - wide * wide).sqrt();
                domes::lens(s, self.at(self.near + wide, 0.0, z + up), wide, r)
            }
            Shape::Strips(t, at) => self.strips(s, z, t, at),
            Shape::Ring(t) => {
                let (far, o) = (self.near + t, [MID, MID, z + t]);
                let v = s.vertex([MID + far + t, MID, z + t]);
                let major = s.arc(v, v, o, Z, X, far + t);
                let minor = s.arc(v, v, [MID + far, MID, z + t], [0.0, -1.0, 0.0], X, t);
                let side = s.torus(o, Z, X, far, t);
                let round = [(major, true), (minor, true), (major, false), (minor, false)];
                vec![s.face(side, true, &round)]
            }
        }
    }

    /// The faces of a ring of [`Shape::Strips`], from the height `z` up.
    fn strips(&self, s: &mut Step, z: f64, t: f64, at: [f64; 2]) -> Vec<usize> {
        let (far, up) = (self.near + t, z + t);
        let ends = at.map(|deg| {
            let (sin, cos) = deg.to_radians().sin_cos();
            let (r, level) = (far + t * cos, up + t * sin);
            let v = s.vertex([MID + r, MID, level]);
            (v, s.arc(v, v, [MID, MID, level], Z, X, r))
        });
        let mut face = |(v, low): ((usize, P), usize), (w, high): ((usize, P), usize)| {
            let seam = s.arc(v, w, [MID + far, MID, up], [0.0, -1.0, 0.0], X, t);
            let side = s.torus([MID, MID, up], Z, X, far, t);
            let round = [(low, true), (seam, true), (high, false), (seam, false)];
            s.face(side, true, &round)
        };
        vec![face(ends[0], ends[1]), face(ends[1], ends[0])]
    }

    /// An upright prism over the corners (out, beside), counter-clockwise.
    fn prism(&self, s: &mut Step, z: f64, corners: &[(f64, f64)]) -> Vec<usize> {
        let n = corners.len();
        let at = |z: f64| corners.iter().map(move |(o, b)| self.at(*o, *b, z));
        let low: Vec<(usize, P)> = at(z).map(|p| s.vertex(p)).collect();
        let high: Vec<(usize, P)> = at(z + THICK).map(|p| s.vertex(p)).collect();
        let under: Vec<usize> = (0..n).map(|i| s.line(low[i], low[(i + 1) % n])).collect();
        let over: Vec<usize> = (0..n).map(|i| s.line(high[i], high[(i + 1) % n])).collect();
        let up: Vec<usize> = (0..n).map(|i| s.line(low[i], high[i])).collect();
        let mut faces = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let ((o0, b0), (o1, b1)) = (corners[i], corners[j]);
            let long = (o1 - o0).hypot(b1 - b0);
            let normal = self.way((b1 - b0) / long, (o0 - o1) / long);
            let side = s.plane(low[i].1, normal, Z);
            let round = [
                (under[i], true),
                (up[j], true),
                (over[i], false),
                (up[i], false),
            ];
            faces.push(s.face(side, true, &round));
        }
        let top = s.plane(high[0].1, Z, X);
        let around: Vec<(usize, bool)> = over.iter().map(|e| (*e, true)).collect();
        faces.push(s.face(top, true, &around));
        let bottom = s.plane(low[0].1, [0.0, 0.0, -1.0], X);
        let around: Vec<(usize, bool)> = under.iter().rev().map(|e| (*e, false)).collect();
        faces.push(s.face(bottom, true, &around));
        faces
    }

    fn piece(&self, s: &mut Step, z: f64, (r, lean): (f64, f64), spline: bool) -> Vec<usize> {
        // The side of the piece at the share `t` of its height, and how it goes on there.
        let out = |t: f64| self.near + lean * (1.0 - t);
        let beside = |t: f64| (r * r - out(t).powi(2)).sqrt();
        let edge = |t: f64, side: f64| self.at(out(t), side * beside(t), z + t * THICK);
        let on = |t: f64, side: f64, by: f64| {
            let way = self.way(-lean, side * out(t) * lean / beside(t));
            let p = edge(t, side);
            [p[0] + by * way[0], p[1] + by * way[1], p[2] + by * THICK]
        };
        let low = [-1.0, 1.0].map(|side| s.vertex(edge(0.0, side)));
        let high = [-1.0, 1.0].map(|side| s.vertex(edge(1.0, side)));
        let up = [0, 1].map(|i| {
            if lean == 0.0 {
                return s.line(low[i], high[i]);
            }
            let side = [-1.0, 1.0][i];
            let third = 1.0 / 3.0;
            let poles = [
                low[i].1,
                on(0.0, side, third),
                on(1.0, side, -third),
                high[i].1,
            ];
            s.bspline_edge(low[i], high[i], 3, &poles)
        });
        let [o_low, o_high] = [z, z + THICK].map(|z| [MID, MID, z]);
        // Round from the first end to the second, and straight back.
        let arcs = [
            s.arc(low[0], low[1], o_low, Z, X, r),
            s.arc(high[0], high[1], o_high, Z, X, r),
        ];
        let lines = [s.line(low[1], low[0]), s.line(high[1], high[0])];
        let wall = s.cylinder(o_low, Z, X, r);
        let round = [
            (arcs[0], true),
            (up[1], true),
            (arcs[1], false),
            (up[0], false),
        ];
        let mut faces = vec![s.face(wall, true, &round)];
        let long = THICK.hypot(lean);
        let mut normal = self.way(-THICK / long, 0.0);
        normal[2] = -lean / long;
        let side = s.plane(low[0].1, normal, self.way(0.0, 1.0));
        let round = [
            (lines[0], true),
            (up[0], true),
            (lines[1], false),
            (up[1], false),
        ];
        faces.push(s.face(side, true, &round));
        for (k, up) in [(0, -1.0), (1, 1.0)] {
            let level = z + k as f64 * THICK;
            let flat = if spline {
                // u x v points up, or down for the lower one.
                let far = 2.0 * r;
                let row = |x: f64| {
                    vec![
                        [MID + x, MID - up * far, level],
                        [MID + x, MID + up * far, level],
                    ]
                };
                s.bspline((1, 1), &[row(-far), row(far)], None)
            } else {
                s.plane([MID, MID, level], [0.0, 0.0, up], X)
            };
            let round = if k == 1 {
                [(arcs[k], true), (lines[k], true)]
            } else {
                [(lines[k], false), (arcs[k], false)]
            };
            faces.push(s.face(flat, true, &round));
        }
        faces
    }
}

/// The wall of a cylinder from `o` along `axis`, `long` long, with its two edges: (edge at `o`, the
/// other, face). `out` is true when the metal is inside it.
fn tube(s: &mut Step, o: P, axis: P, r: f64, long: f64, out: bool) -> (usize, usize, usize) {
    let x = if axis[2].abs() > 0.5 { X } else { Z };
    let on = |far: f64| [0, 1, 2].map(|k| o[k] + axis[k] * far + x[k] * r);
    let end = [0, 1, 2].map(|k| o[k] + axis[k] * long);
    let (a, b) = (s.vertex(on(0.0)), s.vertex(on(long)));
    let (low, high) = (s.arc(a, a, o, axis, x, r), s.arc(b, b, end, axis, x, r));
    let (seam, wall) = (s.line(a, b), s.cylinder(o, axis, x, r));
    let mut round = [(low, true), (seam, true), (high, false), (seam, false)];
    if !out {
        round.reverse();
        round.iter_mut().for_each(|e| e.1 = !e.1);
    }
    (low, high, s.face(wall, out, &round))
}

/// The wall `wall` with the flat faces at both ends of the rings (low, high), the outer one first.
fn caps(s: &mut Step, o: P, rings: &[(usize, usize)], wall: usize) -> Vec<usize> {
    let bottom = s.plane(o, [0.0, 0.0, -1.0], X);
    let top = s.plane([o[0], o[1], o[2] + THICK], Z, X);
    let low: Vec<[(usize, bool); 1]> = rings
        .iter()
        .enumerate()
        .map(|(i, r)| [(r.0, i > 0)])
        .collect();
    let high: Vec<[(usize, bool); 1]> = rings
        .iter()
        .enumerate()
        .map(|(i, r)| [(r.1, i == 0)])
        .collect();
    let low: Vec<&[(usize, bool)]> = low.iter().map(|l| &l[..]).collect();
    let high: Vec<&[(usize, bool)]> = high.iter().map(|l| &l[..]).collect();
    let (low, high) = (
        s.face_with_holes(bottom, true, &low),
        s.face_with_holes(top, true, &high),
    );
    vec![wall, low, high]
}
