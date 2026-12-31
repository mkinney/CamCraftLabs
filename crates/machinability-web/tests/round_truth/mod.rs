//! What a tool sees of the rounds of a turned part, worked out without a mesh and without the code
//! under test (CamCraftLabs#1638): the profile is cut into very short lines, a ray up runs along one
//! radius of it, and a ray to the side crosses the circles that the profile makes at its height.
//! Provenance: our own geometry.

use std::f64::consts::PI;

pub type P2 = [f64; 2];
pub type V = [f64; 3];

/// Steps of a round of the profile: at R8 the lines lie within 0.00001 mm of it.
const STEPS: usize = 500;
/// How far a point is taken off the surface, mm: far above the error of the short lines.
const OFF: f64 = 1e-4;

/// A round of the profile: its middle, its radius (below 0 when the material is outside it), the
/// angle at which it starts and how far it turns.
#[derive(Clone, Copy, Debug)]
pub struct Arc {
    pub middle: P2,
    pub radius: f64,
    pub first: f64,
    pub bend: f64,
}

/// Solids turned about Z, each a chain of corners (r, z) with a radius, the material on its left.
#[derive(Default)]
pub struct Truth {
    lines: Vec<[P2; 2]>,
}

impl Truth {
    /// Adds a solid. Returns its rounds, each with the number of its piece of the profile (a sharp
    /// corner ends one piece, a rounded one ends a line and is a piece itself).
    pub fn solid(&mut self, corners: &[(P2, f64)]) -> Vec<(usize, Arc)> {
        let mut rounds = Vec::new();
        let (mut at, mut piece) = (corners[0].0, 0);
        for k in 1..corners.len() {
            let (p, r) = corners[k];
            if r == 0.0 {
                self.lines.push([at, p]);
                (at, piece) = (p, piece + 1);
                continue;
            }
            // Both lines moved by `r` to the inside of the bend meet at the middle.
            let (u, w) = (way(corners[k - 1].0, p), way(p, corners[k + 1].0));
            let bend = (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1]);
            let radius = r * bend.signum();
            let back = r * (bend.abs() / 2.0).tan();
            let start = [p[0] - u[0] * back, p[1] - u[1] * back];
            let middle = [start[0] - u[1] * radius, start[1] + u[0] * radius];
            let first = (start[1] - middle[1]).atan2(start[0] - middle[0]);
            let arc = Arc {
                middle,
                radius,
                first,
                bend,
            };
            let on = |i: usize| arc.at(i as f64 / STEPS as f64);
            self.lines.push([at, start]);
            self.lines.extend((0..STEPS).map(|i| [on(i), on(i + 1)]));
            rounds.push((piece + 1, arc));
            (at, piece) = (on(STEPS), piece + 2);
        }
        rounds
    }

    /// Whether a ray from the point of `arc` nearest to `p` runs free along the axis `d`. A point of
    /// a mesh can lie a chord past the end of the round: then it is a hair before that end.
    pub fn free(&self, arc: &Arc, p: V, d: V) -> bool {
        let turn = p[1].atan2(p[0]);
        let a = (p[2] - arc.middle[1]).atan2(p[0].hypot(p[1]) - arc.middle[0]);
        let half = arc.first + arc.bend / 2.0;
        let past = (a - half + PI).rem_euclid(2.0 * PI) - PI;
        let most = arc.bend.abs() / 2.0 - 1e-4;
        let a = half + past.clamp(-most, most);
        let out = arc.radius.abs() + OFF * arc.radius.signum();
        let [r, z] = [arc.middle[0] + out * a.cos(), arc.middle[1] + out * a.sin()];
        if d[2] != 0.0 {
            return !self.levels(r, 0).iter().any(|at| (at - z) * d[2] > 0.0);
        }
        let start = [r * turn.cos(), r * turn.sin()];
        let along = start[0] * d[0] + start[1] * d[1];
        let beside = start[0] * d[1] - start[1] * d[0];
        !self.levels(z, 1).iter().any(|circle| {
            let half = circle * circle - beside * beside;
            half >= 0.0 && half.sqrt() - along > 0.0
        })
    }

    /// Where the lines cross `value` of the coordinate `k`: the other coordinate.
    fn levels(&self, value: f64, k: usize) -> Vec<f64> {
        let cross = |[a, b]: &[P2; 2]| {
            let over = (a[k] > value) != (b[k] > value);
            let part = (value - a[k]) / (b[k] - a[k]);
            over.then(|| a[1 - k] + part * (b[1 - k] - a[1 - k]))
        };
        self.lines.iter().filter_map(cross).collect()
    }

    /// The share of the area of a round that faces the top, and the share that a tool from the top
    /// sees.
    pub fn top_view(&self, arc: &Arc) -> (f64, f64) {
        let (mut all, mut facing, mut seen) = (0.0, 0.0, 0.0);
        for i in 0..1000 {
            let q = arc.at((i as f64 + 0.5) / 1000.0);
            all += q[0];
            if (q[1] - arc.middle[1]) * arc.radius > 0.0 {
                facing += q[0];
                if self.free(arc, [q[0], 0.0, q[1]], [0.0, 0.0, 1.0]) {
                    seen += q[0];
                }
            }
        }
        (facing / all, seen / all)
    }
}

impl Arc {
    /// The point of the round at the share `t` of its turn.
    pub fn at(&self, t: f64) -> P2 {
        let a = self.first + self.bend * t;
        let r = self.radius.abs();
        [self.middle[0] + r * a.cos(), self.middle[1] + r * a.sin()]
    }
}

fn way(a: P2, b: P2) -> P2 {
    let l = (b[0] - a[0]).hypot(b[1] - a[1]);
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}
