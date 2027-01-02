//! A boss on a plate, or a pocket in a block, with drafted walls and round corners.
//! Provenance: our own code on `stepgen`.

use super::{Cut, DOWN, Loop, Vertex, Work};
use crate::stepgen::{P, X, Y, Z};

/// A rectangle with round corners that grows and shrinks with the height: its middle, half its
/// sides, the radius of its corners, and at each height how much wider it is on each side.
#[derive(Clone, Debug)]
pub struct Drafted {
    pub middle: [f64; 2],
    pub half: [f64; 2],
    pub corner: f64,
    /// (height, more), from the bottom up.
    pub levels: Vec<[f64; 2]>,
    /// A boss on the plate; else a pocket.
    pub boss: bool,
}

/// The four middles of the corners.
fn corners(d: &Drafted) -> [[f64; 2]; 4] {
    let [a, b] = [0, 1].map(|k| d.half[k] - d.corner);
    [[a, b], [-a, b], [-a, -b], [a, -b]].map(|c| [d.middle[0] + c[0], d.middle[1] + c[1]])
}

const OUT: [P; 4] = [X, Y, [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]];

/// The points and the edges of one level.
type Ring = ([Vertex; 8], [usize; 8]);

fn ccw(r: &Ring) -> Loop {
    r.1.iter().map(|e| (*e, true)).collect()
}

fn cw(r: &Ring) -> Loop {
    r.1.iter().rev().map(|e| (*e, false)).collect()
}

/// The STEP text: the plate or block has the given size; the cuts go from the top of the boss, or
/// of the block, to the bottom.
pub fn drafted(size: P, shape: &Drafted, cuts: &[Cut]) -> String {
    let mut w = Work::new(0.0);
    let last = shape.levels[shape.levels.len() - 1][0];
    let high = if shape.boss { last } else { size[2] };
    for c in cuts {
        w.cut(c, [size[0], size[1], high]);
    }
    let rings: Vec<Ring> = shape.levels.iter().map(|l| w.level(shape, *l)).collect();
    for (l, r) in shape.levels.windows(2).zip(rings.windows(2)) {
        w.band_of(shape, [l[0], l[1]], [&r[0], &r[1]]);
    }
    let (low, up) = (&rings[0], &rings[rings.len() - 1]);
    if shape.boss {
        let inner = std::mem::take(&mut w.top);
        let top = w.s.plane([0.0, 0.0, last], Z, X);
        w.side(top, ccw(up), &inner);
        w.top.push(cw(low));
    } else {
        let floor = w.s.plane([0.0, 0.0, shape.levels[0][0]], Z, X);
        w.side(floor, ccw(low), &[]);
        w.top.push(cw(up));
    }
    w.block(size, 0.0, false);
    w.s.text(&w.faces)
}

impl Work {
    /// The edges round the shape at one level, counter-clockwise from above: the round of a corner
    /// (even), then the side after it (odd).
    fn level(&mut self, d: &Drafted, [z, more]: [f64; 2]) -> Ring {
        let (r, c) = (d.corner + more, corners(d));
        let v = [0, 1, 2, 3, 4, 5, 6, 7].map(|i: usize| {
            let (m, out) = (c[i / 2], OUT[i.div_ceil(2) % 4]);
            self.s.vertex([m[0] + r * out[0], m[1] + r * out[1], z])
        });
        let e = [0, 1, 2, 3, 4, 5, 6, 7].map(|i: usize| {
            let (a, b, m) = (v[i], v[(i + 1) % 8], c[i / 2]);
            if i.is_multiple_of(2) {
                self.s.arc(a, b, [m[0], m[1], z], Z, X, r)
            } else {
                self.s.line(a, b)
            }
        });
        (v, e)
    }

    fn band_of(&mut self, d: &Drafted, l: [[f64; 2]; 2], r: [&Ring; 2]) {
        let up = [0, 1, 2, 3, 4, 5, 6, 7].map(|i| self.s.line(r[0].0[i], r[1].0[i]));
        let (deep, grows) = (l[1][0] - l[0][0], l[1][1] - l[0][1]);
        let far = deep.hypot(grows);
        for i in 0..8_usize {
            let flat = !i.is_multiple_of(2);
            let surface = if flat {
                let out = OUT[i.div_ceil(2) % 4];
                let sign = if d.boss { 1.0 } else { -1.0 };
                let n = [out[0] * deep, out[1] * deep, -grows].map(|x| sign * x / far);
                self.s.plane(r[0].0[i].1, n, [-out[1], out[0], 0.0])
            } else {
                let m = corners(d)[i / 2];
                let o = |k: usize| [m[0], m[1], l[k][0]];
                let radius = |k: usize| d.corner + l[k][1];
                let half = (grows.abs() / deep).atan();
                if grows == 0.0 {
                    self.s.cylinder(o(0), Z, X, radius(0))
                } else if grows > 0.0 {
                    self.s.cone(o(1), Z, X, radius(1), half)
                } else {
                    self.s.cone(o(0), DOWN, X, radius(0), half)
                }
            };
            let round: Loop = vec![
                (r[0].1[i], true),
                (up[(i + 1) % 8], true),
                (r[1].1[i], false),
                (up[i], false),
            ];
            let turned: Loop = round.iter().rev().map(|e| (e.0, !e.1)).collect();
            let face = if d.boss {
                self.s.face(surface, true, &round)
            } else {
                self.s.face(surface, flat, &turned)
            };
            self.faces.push(face);
        }
    }
}
