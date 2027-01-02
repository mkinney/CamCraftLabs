//! More shapes for the test parts with holes: a hole that leans, a cross hole through a round bar, a
//! hole that is open at the side x = 0, a blind hole, and a chamfer or a round along the top edge of
//! that side. A mouth that is no circle is a chain of cubic curves with the exact points and
//! tangents. Provenance: our own code on `stepgen` (Hermite form of a cubic, a textbook method).

use super::{DOWN, Loop, Vertex, Work};
use crate::stepgen::{P, X, Y, Z};
use std::f64::consts::TAU;

/// The curves of one mouth.
const PIECES: usize = 24;

/// The edge of the block between its top and its side x = 0.
#[derive(Clone, Copy, PartialEq)]
pub enum Rim {
    /// 45 degrees, this wide on the top and on the side.
    Chamfer(f64),
    /// Round, with this radius.
    Round(f64),
}

pub(super) fn turned_round(l: &[(usize, bool)]) -> Loop {
    l.iter().rev().map(|e| (e.0, !e.1)).collect()
}

impl Work {
    /// A closed chain of edges through `at(angle)`, whose derivative is `along(angle)`.
    pub(super) fn mouth(
        &mut self,
        at: &dyn Fn(f64) -> P,
        along: &dyn Fn(f64) -> P,
    ) -> (Loop, Vertex) {
        let step = TAU / PIECES as f64;
        let v: Vec<Vertex> = (0..PIECES)
            .map(|i| self.s.vertex(at(i as f64 * step)))
            .collect();
        let edges = (0..PIECES).map(|i| {
            let (a, b) = (v[i], v[(i + 1) % PIECES]);
            let (da, db) = (along(i as f64 * step), along((i + 1) as f64 * step));
            let p = [0, 1, 2].map(|k| a.1[k] + da[k] * step / 3.0);
            let q = [0, 1, 2].map(|k| b.1[k] - db[k] * step / 3.0);
            (self.s.bspline_edge(a, b, 3, &[a.1, p, q, b.1]), true)
        });
        (edges.collect(), v[0])
    }

    /// The wall of a hole between two mouths that run round its axis, the first one lower on it.
    pub(super) fn tunnel(&mut self, surface: usize, low: &(Loop, Vertex), high: &(Loop, Vertex)) {
        let seam = self.s.line(low.1, high.1);
        let mut round: Loop = vec![(seam, true)];
        round.extend(high.0.iter());
        round.push((seam, false));
        round.extend(turned_round(&low.0));
        self.faces.push(self.s.face(surface, false, &round));
    }

    /// A through hole that leans by `lean` (radians) towards +x; `at` is on its axis at z = 0.
    pub(super) fn leaning(&mut self, at: [f64; 2], r: f64, lean: f64, high: f64) {
        let (sin, cos) = lean.sin_cos();
        let mouths = [0.0, high].map(|z| {
            let x = at[0] + z * sin / cos;
            self.mouth(&|a| [x + r * a.cos() / cos, at[1] + r * a.sin(), z], &|a| {
                [-r * a.sin() / cos, r * a.cos(), 0.0]
            })
        });
        let o = [at[0], at[1], 0.0];
        let surface = self.s.cylinder(o, [sin, 0.0, cos], [cos, 0.0, -sin], r);
        self.tunnel(surface, &mouths[0], &mouths[1]);
        self.bottom.push(mouths[0].0.clone());
        self.top.push(turned_round(&mouths[1].0));
    }

    /// A hole along Y right through a round bar of radius `bar`, its axis at x = `off` and `z`.
    pub(super) fn cross(&mut self, off: f64, z: f64, r: f64, bar: f64) {
        let mouths = [-1.0, 1.0].map(|side| {
            let x = move |a: f64| off + r * a.sin();
            let y = move |a: f64| side * (bar * bar - x(a) * x(a)).sqrt();
            self.mouth(&|a| [x(a), y(a), z + r * a.cos()], &|a| {
                let dx = r * a.cos();
                [dx, -x(a) * dx / y(a), -r * a.sin()]
            })
        });
        let surface = self.s.cylinder([off, 0.0, z], Y, Z, r);
        self.tunnel(surface, &mouths[0], &mouths[1]);
        self.skin.push(mouths[0].0.clone());
        self.skin.push(turned_round(&mouths[1].0));
    }

    /// A blind hole with a flat end at `z`, from the top of the part (`high`) or from its bottom.
    pub(super) fn blind(&mut self, at: [f64; 2], r: f64, z: f64, high: Option<f64>) {
        let o = |z: f64| [at[0], at[1], z];
        let [low, up] = high.map_or([0.0, z], |h| [z, h]);
        let rings = [low, up].map(|z| super::ring(&mut self.s, o(z), Z, X, r));
        let wall = super::band(&mut self.s, (o(low), r), (o(up), r), rings, true);
        self.faces.push(wall);
        let top = high.is_some();
        let plane = self.s.plane(o(z), if top { Z } else { DOWN }, X);
        let end = [(rings[usize::from(!top)].0, top)];
        self.faces.push(self.s.face(plane, true, &end));
        if top {
            self.top.push(vec![(rings[1].0, false)]);
        } else {
            self.bottom.push(vec![(rings[0].0, true)]);
        }
    }

    /// A blind hole with a drill point of 90 degrees, its tip at `z`.
    pub(super) fn drilled(&mut self, at: [f64; 2], r: f64, z: f64, high: Option<f64>) {
        let o = |z: f64| [at[0], at[1], z];
        // The cone starts one radius before the tip.
        let wide = if high.is_some() { z + r } else { z - r };
        let mouth = high.unwrap_or(0.0);
        let [low, up] = [wide.min(mouth), wide.max(mouth)];
        let rings = [low, up].map(|z| super::ring(&mut self.s, o(z), Z, X, r));
        let wall = super::band(&mut self.s, (o(low), r), (o(up), r), rings, true);
        self.faces.push(wall);
        let top = high.is_some();
        let (rim, tip) = (rings[usize::from(!top)], self.s.vertex(o(z)));
        let axis = if top { Z } else { DOWN };
        let half = std::f64::consts::FRAC_PI_4;
        let cone = self.s.cone(o(wide), axis, X, r, half);
        let seam = self.s.line(tip, rim.1);
        let round = [(seam, true), (rim.0, top), (seam, false)];
        self.faces.push(self.s.face(cone, false, &round));
        if top {
            self.top.push(vec![(rings[1].0, false)]);
        } else {
            self.bottom.push(vec![(rings[0].0, true)]);
        }
    }

    /// The block `size` whose side x = 0 is cut open by an upright hole with its axis at `at`.
    pub(super) fn open_block(&mut self, size: P, at: [f64; 2], r: f64) {
        let [l, w, h] = size;
        let half = (r * r - at[0] * at[0]).sqrt();
        let (y0, y1) = (at[1] - half, at[1] + half);
        // Counter-clockwise from above; the arc of the hole joins the last two but one, clockwise.
        let round = [[0.0, 0.0], [l, 0.0], [l, w], [0.0, w], [0.0, y1], [0.0, y0]];
        let s = &mut self.s;
        let v = [0.0, h].map(|z| round.map(|p| s.vertex([p[0], p[1], z])));
        let o = |z: f64| [at[0], at[1], z];
        let level = [0, 1].map(|k| {
            [0, 1, 2, 3, 4, 5].map(|i| {
                if i == 4 {
                    (s.arc(v[k][5], v[k][4], o([0.0, h][k]), Z, X, r), false)
                } else {
                    (s.line(v[k][i], v[k][(i + 1) % 6]), true)
                }
            })
        });
        let up = [0, 1, 2, 3, 4, 5].map(|i| s.line(v[0][i], v[1][i]));
        for i in 0..6 {
            let at = v[0][i].1;
            let (surface, same) = match i {
                0 => (s.plane(at, [0.0, -1.0, 0.0], X), true),
                1 => (s.plane(at, X, Y), true),
                2 => (s.plane(at, Y, X), true),
                4 => (s.cylinder(o(0.0), Z, X, r), false),
                _ => (s.plane(at, [-1.0, 0.0, 0.0], Y), true),
            };
            let (low, high) = (level[0][i], level[1][i]);
            let round = [
                low,
                (up[(i + 1) % 6], true),
                (high.0, !high.1),
                (up[i], false),
            ];
            self.faces.push(s.face(surface, same, &round));
        }
        let ends = [turned_round(&level[0]), level[1].to_vec()];
        self.ends([[0.0; 3], [0.0, 0.0, h]], ends);
    }

    /// The block `size` whose upright edge at x = 0, y = 0 is round with the radius `r`.
    pub(super) fn cornered_block(&mut self, size: P, r: f64) {
        let [l, w, h] = size;
        // Counter-clockwise from above; the round runs from the last one to the first.
        let round = [[r, 0.0], [l, 0.0], [l, w], [0.0, w], [0.0, r]];
        let s = &mut self.s;
        let v = [0.0, h].map(|z| round.map(|p| s.vertex([p[0], p[1], z])));
        let level = [0, 1].map(|k| {
            [0, 1, 2, 3, 4].map(|i| match i {
                4 => s.arc(v[k][4], v[k][0], [r, r, [0.0, h][k]], Z, X, r),
                _ => s.line(v[k][i], v[k][i + 1]),
            })
        });
        let up = [0, 1, 2, 3, 4].map(|i| s.line(v[0][i], v[1][i]));
        for i in 0..5 {
            let at = v[0][i].1;
            let surface = match i {
                0 => s.plane(at, [0.0, -1.0, 0.0], X),
                1 => s.plane(at, X, Y),
                2 => s.plane(at, Y, X),
                3 => s.plane(at, [-1.0, 0.0, 0.0], Y),
                _ => s.cylinder([r, r, 0.0], Z, X, r),
            };
            let round = [
                (level[0][i], true),
                (up[(i + 1) % 5], true),
                (level[1][i], false),
                (up[i], false),
            ];
            self.faces.push(s.face(surface, true, &round));
        }
        let ends = [0, 1].map(|k| level[k].map(|e| (e, true)).to_vec());
        let [low, high] = ends;
        self.ends([[0.0; 3], [0.0, 0.0, h]], [turned_round(&low), high]);
    }

    /// The block `size` with a chamfer or a round between its top and its side x = 0.
    pub(super) fn rimmed_block(&mut self, size: P, rim: Rim) {
        let [l, w, h] = size;
        let (Rim::Chamfer(c) | Rim::Round(c)) = rim;
        // Seen along +y (x to the right, z up) this runs clockwise.
        let line = [[0.0, 0.0], [0.0, h - c], [c, h], [l, h], [l, 0.0]];
        let s = &mut self.s;
        let v = [0.0, w].map(|y| line.map(|p| s.vertex([p[0], y, p[1]])));
        let middle = |y: f64| [c, y, h - c];
        let ring = [0, 1].map(|k| {
            [0, 1, 2, 3, 4].map(|i| match rim {
                Rim::Round(r) if i == 1 => s.arc(v[k][1], v[k][2], middle([0.0, w][k]), Y, Z, r),
                _ => s.line(v[k][i], v[k][(i + 1) % 5]),
            })
        });
        let deep = [0, 1, 2, 3, 4].map(|i| s.line(v[0][i], v[1][i]));
        let lean = std::f64::consts::FRAC_1_SQRT_2;
        // The strip between the two rings on line `i`, counter-clockwise seen from outside.
        let strip = |i: usize| {
            vec![
                (ring[0][i], false),
                (deep[i], true),
                (ring[1][i], true),
                (deep[(i + 1) % 5], false),
            ]
        };
        for i in [0, 1, 3] {
            let at = v[0][i].1;
            let surface = match (i, rim) {
                (0, _) => s.plane(at, [-1.0, 0.0, 0.0], Y),
                (1, Rim::Round(r)) => s.cylinder(middle(0.0), Y, Z, r),
                (1, _) => s.plane(at, [-lean, 0.0, lean], Y),
                _ => s.plane(at, X, Y),
            };
            self.faces.push(s.face(surface, true, &strip(i)));
        }
        for (k, normal) in [(0, [0.0, -1.0, 0.0]), (1, Y)] {
            let surface = s.plane(v[k][0].1, normal, X);
            let round: Loop = ring[k].iter().map(|e| (*e, true)).collect();
            let round = if k == 0 { round } else { turned_round(&round) };
            self.faces.push(s.face(surface, true, &round));
        }
        self.ends([[0.0; 3], [0.0, 0.0, h]], [strip(4), strip(2)]);
    }
}
