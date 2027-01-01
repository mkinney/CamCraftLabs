//! A loose whole ring (torus) over the hole of [`super::mouths`] whose axis leans about Y, as STEP
//! text (CamCraftLabs#1617). Our own code; the entities are those of ISO 10303-42.

use super::mouths::MID;
use super::{P, Step};
use std::f64::consts::TAU;

/// The ring. Its seam is on the side of +X.
#[derive(Debug, Clone, Copy)]
pub struct Leaning {
    /// The radius of the circle on which the middle of the tube runs, and that of the tube.
    pub far: f64,
    pub tube: f64,
    /// How much the axis leans, in degrees.
    pub lean: f64,
    /// The number of faces round the axis.
    pub parts: usize,
}

impl Leaning {
    /// The axis of the ring, the way to its seam, and the third way (Y).
    fn ways(&self) -> [P; 3] {
        let (sin, cos) = self.lean.to_radians().sin_cos();
        [[sin, 0.0, cos], [cos, 0.0, -sin], [0.0, 1.0, 0.0]]
    }

    /// The point `out` from the middle of the ring at the angle `t` round it, and `up` along it.
    fn at(&self, o: P, t: f64, out: f64, up: f64) -> P {
        let [z, x, y] = self.ways();
        let (sin, cos) = t.sin_cos();
        [0, 1, 2].map(|k| o[k] + out * (cos * x[k] + sin * y[k]) + up * z[k])
    }

    /// How near the axis of the hole the ring comes when its middle lies `beside` it: the least of
    /// its points at each half degree, both ways round.
    pub fn nearest(&self, beside: f64) -> f64 {
        let step = TAU / 720.0;
        let o = [beside, 0.0, 0.0];
        let point = |i: usize, j: usize| {
            let (sin, cos) = (j as f64 * step).sin_cos();
            let p = self.at(
                o,
                i as f64 * step,
                self.far + self.tube * cos,
                self.tube * sin,
            );
            p[0].hypot(p[1])
        };
        let all = (0..720).flat_map(|i| (0..720).map(move |j| (i, j)));
        all.map(|(i, j)| point(i, j)).fold(f64::MAX, f64::min)
    }

    /// Its faces, with its lowest point at the height `z`.
    pub(super) fn faces(&self, s: &mut Step, beside: f64, z: f64) -> Vec<usize> {
        let high = self.far * self.lean.to_radians().sin() + self.tube;
        let o = [MID + beside, MID, z + high];
        let [axis, x, _] = self.ways();
        let (far, tube, n) = (self.far, self.tube, self.parts);
        let turn = |i: usize| TAU * i as f64 / n as f64;
        let ends: Vec<(usize, P)> = (0..n)
            .map(|i| s.vertex(self.at(o, turn(i), far + tube, 0.0)))
            .collect();
        let major: Vec<usize> = (0..n)
            .map(|i| s.arc(ends[i], ends[(i + 1) % n], o, axis, x, far + tube))
            .collect();
        let minor: Vec<usize> = (0..n)
            .map(|i| {
                let t = turn(i);
                let out = self.at([0.0; 3], t, 1.0, 0.0);
                // From the outside over the top.
                let round = self.at([0.0; 3], t - TAU / 4.0, 1.0, 0.0);
                s.arc(ends[i], ends[i], self.at(o, t, far, 0.0), round, out, tube)
            })
            .collect();
        (0..n)
            .map(|i| {
                let side = s.torus(o, axis, x, far, tube);
                let next = (i + 1) % n;
                let round = [
                    (major[i], true),
                    (minor[next], true),
                    (major[i], false),
                    (minor[i], false),
                ];
                s.face(side, true, &round)
            })
            .collect()
    }
}
