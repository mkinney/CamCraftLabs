//! A bore with any end, upright in a part or square to the axis of a round bar: a flat end, a drill
//! point, a ball, a flat end with a round, and steps and countersinks on the way to its mouth.
//! Provenance: our own code on `stepgen`; the entities are those of ISO 10303-42.

use super::{DOWN, Loop, Vertex, Work};
use crate::stepgen::{P, X, Y, Z};

/// How a bore ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// It goes right through (an upright bore only).
    Through,
    Flat,
    /// A cone with this whole angle (degrees).
    Point(f64),
    Ball,
    /// Flat, with a round of this radius to the wall.
    Round(f64),
}

/// The wall of a bore from its end to its mouth: (depth along the way out, radius). Two points at
/// one depth are a flat step.
#[derive(Clone, Debug)]
pub struct Bore {
    pub wall: Vec<[f64; 2]>,
    pub end: End,
}

/// The frame of a bore: a point of its axis, the way out, and the direction where angles start.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub o: P,
    pub out: P,
    pub x: P,
}

impl Frame {
    pub(super) fn at(&self, t: f64, r: f64) -> P {
        [0, 1, 2].map(|k| self.o[k] + self.out[k] * t + self.x[k] * r)
    }
}

fn less(a: P) -> P {
    a.map(|x| -x)
}

pub(super) fn cross(a: P, b: P) -> P {
    [0, 1, 2].map(|k| {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        a[i] * b[j] - a[j] * b[i]
    })
}

pub(super) fn back(l: &[(usize, bool)]) -> Loop {
    l.iter().rev().map(|e| (e.0, !e.1)).collect()
}

impl Bore {
    /// The depth of its deepest point.
    pub fn tip(&self) -> f64 {
        let [t, r] = self.wall[0];
        match self.end {
            End::Point(whole) => t - r / (whole.to_radians() / 2.0).tan(),
            End::Ball => t - r,
            End::Round(f) => t - f,
            End::Flat | End::Through => t,
        }
    }
}

impl Work {
    pub(super) fn round_edge(&mut self, f: Frame, t: f64, r: f64) -> (Loop, Vertex) {
        let v = self.s.vertex(f.at(t, r));
        let e = self.s.arc(v, v, f.at(t, 0.0), f.out, f.x, r);
        (vec![(e, true)], v)
    }

    /// A wall round the axis from the loop `low` to the loop `high`; the seam joins their starts.
    fn wall_of(&mut self, surface: usize, seam: usize, low: &Loop, high: &Loop) {
        self.wall_with(surface, seam, [low, high], &[]);
    }

    /// The same with the loops of the drillings that come out in it.
    fn wall_with(&mut self, surface: usize, seam: usize, [low, high]: [&Loop; 2], cuts: &[Loop]) {
        let mut round: Loop = vec![(seam, true)];
        round.extend(high);
        round.push((seam, false));
        round.extend(back(low));
        let loops: Vec<&[(usize, bool)]> = std::iter::once(&round)
            .chain(cuts)
            .map(Vec::as_slice)
            .collect();
        let face = self.s.face_with_holes(surface, false, &loops);
        self.faces.push(face);
    }

    /// The faces of a bore whose mouth is `mouth`; the loop of a through bore at its other end.
    pub(super) fn bore(&mut self, f: Frame, bore: &Bore, mouth: (Loop, Vertex)) -> Option<Loop> {
        let last = bore.wall.len() - 1;
        let mut rings: Vec<(Loop, Vertex)> = Vec::new();
        for p in &bore.wall[..last] {
            rings.push(self.round_edge(f, p[0], p[1]));
        }
        rings.push(mouth);
        let opens = std::mem::take(&mut self.in_floors);
        let on = |piece: Option<usize>| -> Vec<&Loop> {
            let here = opens.iter().filter(|x| x.0 == piece);
            here.map(|x| &x.1).collect()
        };
        let through = self.close(f, bore, &rings[0], &on(None));
        let (piece, drilled) = std::mem::take(&mut self.drilled_into);
        for (i, (p, r)) in bore.wall.windows(2).zip(rings.windows(2)).enumerate() {
            let ([t, a], [u, b]) = (p[0], p[1]);
            if t == u {
                let wider = b > a;
                let normal = if wider { f.out } else { less(f.out) };
                let plane = self.s.plane(f.at(t, 0.0), normal, f.x);
                let (outer, inner) = if wider {
                    (r[1].0.clone(), back(&r[0].0))
                } else {
                    (back(&r[0].0), r[1].0.clone())
                };
                let mut loops: Vec<&[(usize, bool)]> = vec![&outer, &inner];
                loops.extend(on(Some(i)).into_iter().map(Vec::as_slice));
                let face = self.s.face_with_holes(plane, true, &loops);
                self.faces.push(face);
                continue;
            }
            let half = ((b - a).abs() / (u - t)).atan();
            let surface = if a == b {
                self.s.cylinder(f.at(t, 0.0), f.out, f.x, a)
            } else if b > a {
                self.s.cone(f.at(u, 0.0), f.out, f.x, b, half)
            } else {
                self.s.cone(f.at(t, 0.0), less(f.out), f.x, a, half)
            };
            let seam = self.s.line(r[0].1, r[1].1);
            let cuts: &[Loop] = if i == piece { &drilled } else { &[] };
            self.wall_with(surface, seam, [&r[0].0, &r[1].0], cuts);
        }
        through
    }

    fn close(
        &mut self,
        f: Frame,
        bore: &Bore,
        ring: &(Loop, Vertex),
        opens: &[&Loop],
    ) -> Option<Loop> {
        let ([t, r], tip) = (bore.wall[0], bore.tip());
        let turn = cross(f.x, f.out);
        match bore.end {
            End::Through => return Some(ring.0.clone()),
            End::Flat => self.disc(f, t, &ring.0, opens),
            End::Point(whole) => {
                let v = self.s.vertex(f.at(tip, 0.0));
                let half = whole.to_radians() / 2.0;
                let cone = self.s.cone(f.at(t, 0.0), f.out, f.x, r, half);
                let seam = self.s.line(v, ring.1);
                self.wall_of(cone, seam, &Vec::new(), &ring.0);
            }
            End::Ball => {
                let v = self.s.vertex(f.at(tip, 0.0));
                let ball = self.s.ball(f.at(t, 0.0), f.out, f.x, r);
                let seam = self.s.arc(v, ring.1, f.at(t, 0.0), turn, less(f.out), r);
                self.wall_of(ball, seam, &Vec::new(), &ring.0);
            }
            End::Round(q) => {
                let low = self.round_edge(f, tip, r - q);
                let torus = self.s.torus(f.at(t, 0.0), f.out, f.x, r - q, q);
                let middle = f.at(t, r - q);
                let seam = self.s.arc(low.1, ring.1, middle, turn, less(f.out), q);
                self.wall_of(torus, seam, &low.0, &ring.0);
                self.disc(f, tip, &low.0, opens);
            }
        }
        None
    }

    /// A flat end with the loops of the holes that open on it.
    fn disc(&mut self, f: Frame, t: f64, ring: &Loop, opens: &[&Loop]) {
        let plane = self.s.plane(f.at(t, 0.0), f.out, f.x);
        let mut loops: Vec<&[(usize, bool)]> = vec![ring];
        loops.extend(opens.iter().map(|l| l.as_slice()));
        let face = self.s.face_with_holes(plane, true, &loops);
        self.faces.push(face);
    }

    /// An upright bore. From the top its depths are heights; from the bottom they are heights
    /// times -1, so that its mouth is at 0.
    pub(super) fn upright(&mut self, at: [f64; 2], bore: &Bore, from_top: bool) {
        self.upright_from(at, bore, from_top, X);
    }

    /// The same with its seams on the side `x`.
    pub(super) fn upright_from(&mut self, at: [f64; 2], bore: &Bore, from_top: bool, x: P) {
        let out = if from_top { Z } else { DOWN };
        let o = [at[0], at[1], 0.0];
        let f = Frame { o, out, x };
        let [t, r] = bore.wall[bore.wall.len() - 1];
        let mouth = self.round_edge(f, t, r);
        let through = self.bore(f, bore, mouth.clone());
        let (near, far) = if from_top {
            (&mut self.top, &mut self.bottom)
        } else {
            (&mut self.bottom, &mut self.top)
        };
        near.push(back(&mouth.0));
        far.extend(through);
    }

    /// A bore along Y from the side y < 0 into the round bar, its axis at x = `off` and `z`. Its
    /// depths are -y; the last part of its wall, a cylinder or a cone, goes on to where the bar ends.
    pub(super) fn cross_bore(&mut self, off: f64, z: f64, bore: &Bore) {
        let [.., [t0, r0], [t1, r1]] = bore.wall[..] else {
            return;
        };
        let bar = self.bar;
        let radius = move |t: f64| r0 + (t - t0) * (r1 - r0) / (t1 - t0);
        // Where the line of the wall at the angle `a` comes out, by halving.
        let at = move |a: f64| {
            let x = |t: f64| off - radius(t) * a.sin();
            let (mut lo, mut hi) = (t0, bar);
            for _ in 0..60 {
                let t = (lo + hi) / 2.0;
                if x(t).hypot(t) < bar {
                    lo = t;
                } else {
                    hi = t;
                }
            }
            [x(lo), -lo, z + radius(lo) * a.cos()]
        };
        let along = move |a: f64| {
            let (p, q) = (at(a - 1e-5), at(a + 1e-5));
            [0, 1, 2].map(|k| (q[k] - p[k]) / 2e-5)
        };
        let mouth = self.mouth(&at, &along);
        let o = [off, 0.0, z];
        let f = Frame {
            o,
            out: less(Y),
            x: Z,
        };
        self.bore(f, bore, mouth.clone());
        self.skin.push(back(&mouth.0));
    }
}
