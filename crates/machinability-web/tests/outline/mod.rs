//! STEP plates with an opening whose outline has straight and round sides (CamCraftLabs#1635), for
//! the tests of upright corners. Provenance: our own code on the writer in `stepgen`.
#![allow(dead_code)] // each test file compiles this module for itself

pub mod steps;

use crate::stepgen::{P, Step, X, Z};
use std::f64::consts::PI;

pub type Q = [f64; 2];

/// A point of an outline, and the centre of the arc from it to the next point; none for a line. An
/// arc goes the way the outline goes round (`left`), or against it.
#[derive(Clone, Copy)]
pub struct Pt {
    pub p: Q,
    pub arc: Option<(Q, bool)>,
}

pub fn line(x: f64, y: f64) -> Pt {
    Pt {
        p: [x, y],
        arc: None,
    }
}

/// An arc round `centre`; `left`: counterclockwise seen from above.
pub fn arc(x: f64, y: f64, centre: Q, left: bool) -> Pt {
    Pt {
        p: [x, y],
        arc: Some((centre, left)),
    }
}

pub fn lines(p: &[Q]) -> Vec<Pt> {
    p.iter().map(|q| line(q[0], q[1])).collect()
}

/// The outline rotated by `deg` degrees about the origin.
pub fn turned(all: &[Pt], deg: f64) -> Vec<Pt> {
    let (s, c) = deg.to_radians().sin_cos();
    let to = |q: Q| [c * q[0] - s * q[1], s * q[0] + c * q[1]];
    let one = |x: &Pt| Pt {
        p: to(x.p),
        arc: x.arc.map(|(o, left)| (to(o), left)),
    };
    all.iter().map(one).collect()
}

/// `n` flats round a circle of radius `r` at the origin, clockwise, for an opening.
pub fn flats(n: usize, r: f64) -> Vec<Pt> {
    let at = |k: usize| -(2.0 * PI * k as f64 / n as f64);
    (0..n)
        .map(|k| line(r * at(k).cos(), r * at(k).sin()))
        .collect()
}

type Vertex = (usize, P);
type Loop = Vec<(usize, bool)>;

/// The walls of one outline, with the material on its left; gives its edges at `z0` and at `z1`.
fn walls(s: &mut Step, all: &[Pt], (z0, z1): (f64, f64), faces: &mut Vec<usize>) -> [Loop; 2] {
    let n = all.len();
    let at = |s: &mut Step, z: f64| -> Vec<Vertex> {
        all.iter().map(|q| s.vertex([q.p[0], q.p[1], z])).collect()
    };
    let (low, high) = (at(s, z0), at(s, z1));
    let ring = |s: &mut Step, v: &[Vertex], z: f64| -> Vec<usize> {
        (0..n)
            .map(|i| {
                let (a, b) = (v[i], v[(i + 1) % n]);
                match all[i].arc {
                    None => s.line(a, b),
                    Some((o, left)) => {
                        let axis = if left { Z } else { [0.0, 0.0, -1.0] };
                        let r = (all[i].p[0] - o[0]).hypot(all[i].p[1] - o[1]);
                        s.arc(a, b, [o[0], o[1], z], axis, X, r)
                    }
                }
            })
            .collect()
    };
    let (bottom, top) = (ring(s, &low, z0), ring(s, &high, z1));
    let up: Vec<usize> = (0..n).map(|i| s.line(low[i], high[i])).collect();
    for i in 0..n {
        let (j, a) = ((i + 1) % n, all[i]);
        let b = all[j].p;
        let (surface, same) = match a.arc {
            None => {
                let l = (b[0] - a.p[0]).hypot(b[1] - a.p[1]);
                let out = [(b[1] - a.p[1]) / l, (a.p[0] - b[0]) / l, 0.0];
                (s.plane(low[i].1, out, Z), true)
            }
            Some((o, left)) => {
                let r = (a.p[0] - o[0]).hypot(a.p[1] - o[1]);
                (s.cylinder([o[0], o[1], 0.0], Z, X, r), left)
            }
        };
        let sides = [
            (bottom[i], true),
            (up[j], true),
            (top[i], false),
            (up[i], false),
        ];
        faces.push(s.face(surface, same, &sides));
    }
    let whole = |e: Vec<usize>| e.into_iter().map(|e| (e, true)).collect();
    [whole(bottom), whole(top)]
}

fn back(all: &Loop) -> Loop {
    all.iter().rev().map(|(e, way)| (*e, !way)).collect()
}

/// A plate `h` high with the outline `outer`, counterclockwise from above, and openings, each
/// clockwise, that go down to their height (0: right through).
pub fn plate(outer: &[Pt], openings: &[(Vec<Pt>, f64)], h: f64) -> String {
    let mut s = Step::new();
    let mut faces = Vec::new();
    let [low, high] = walls(&mut s, outer, (0.0, h), &mut faces);
    let (mut under, mut over) = (vec![back(&low)], vec![high]);
    for (opening, floor) in openings {
        let [low, high] = walls(&mut s, opening, (*floor, h), &mut faces);
        over.push(high);
        if *floor > 0.0 {
            let p = s.plane([0.0, 0.0, *floor], Z, X);
            faces.push(s.face(p, true, &back(&low)));
        } else {
            under.push(back(&low));
        }
    }
    for (z, normal, loops) in [(0.0, [0.0, 0.0, -1.0], under), (h, Z, over)] {
        let p = s.plane([0.0, 0.0, z], normal, X);
        let loops: Vec<&[(usize, bool)]> = loops.iter().map(|l| &l[..]).collect();
        faces.push(s.face_with_holes(p, true, &loops));
    }
    s.text(&faces)
}

/// A rectangle about the origin, counterclockwise.
pub fn rect(x: f64, y: f64) -> Vec<Pt> {
    let (x, y) = (x / 2.0, y / 2.0);
    lines(&[[-x, -y], [x, -y], [x, y], [-x, y]])
}

/// The same, clockwise, for an opening.
pub fn window(x: f64, y: f64) -> Vec<Pt> {
    rect(x, y).into_iter().rev().collect()
}

/// A round opening of radius `r` at the origin, closed by a flat that meets it at a turn of `deg`
/// degrees: the flat lies `r cos(deg)` right of the middle.
pub fn d_shape(r: f64, deg: f64) -> Vec<Pt> {
    let (s, c) = deg.to_radians().sin_cos();
    vec![line(r * c, r * s), arc(r * c, -r * s, [0.0; 2], false)]
}

/// An opening 60 x 40 with a round rib of radius `r` that stands out of its lower wall and meets it
/// at a turn of `deg` degrees on both sides.
pub fn ribbed(r: f64, deg: f64) -> Vec<Pt> {
    let (s, c) = deg.to_radians().sin_cos();
    let centre = [0.0, -20.0 - r * c];
    vec![
        line(30.0, 20.0),
        line(30.0, -20.0),
        arc(r * s, -20.0, centre, true),
        line(-r * s, -20.0),
        line(-30.0, -20.0),
        line(-30.0, 20.0),
    ]
}
